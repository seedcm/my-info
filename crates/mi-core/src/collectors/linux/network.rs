//! Network interfaces, addresses, traffic counters and wireless signal.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{NetworkInfo, Report, WirelessInfo};
use crate::sections::Sections;
use crate::util;

use super::Collector;
use super::inventory;

pub struct NetworkCollector;

impl Collector for NetworkCollector {
    fn id(&self) -> &'static str {
        "linux.network"
    }

    fn sections(&self) -> Sections {
        Sections::NETWORK
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.networks = (*networks(ctx)).clone();
        if report
            .networks
            .iter()
            .all(|network| network.ipv4.is_empty())
            && ctx.read("/proc/net/fib_trie").is_none()
        {
            report.note(
                "IPv4 address discovery is unavailable on this system (/proc/net/fib_trie is restricted).",
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
struct Route {
    destination: u32,
    prefix: u8,
    gateway: String,
    interface: String,
}

/// Cached network inventory.
pub fn networks(ctx: &Context) -> Arc<Vec<NetworkInfo>> {
    ctx.cached("linux.networks", || build_networks(ctx))
}

fn build_networks(ctx: &Context) -> Vec<NetworkInfo> {
    let routes = routes(ctx);
    let ipv4 = ipv4_by_interface(ctx, &routes);
    let ipv6 = ipv6_by_interface(ctx);
    let wireless = wireless_info(ctx);
    let mut networks = Vec::new();

    for path in util::list_dir(ctx.path("/sys/class/net")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let base = format!("/sys/class/net/{name}");
        let mac = ctx
            .read(&format!("{base}/address"))
            .map(|value| ctx.privacy.mac(value));
        let state = ctx
            .read(&format!("{base}/operstate"))
            .unwrap_or_else(|| "unknown".to_string());
        let mtu = ctx.read_u64(&format!("{base}/mtu"));
        let speed_mbps = ctx
            .read_i64(&format!("{base}/speed"))
            .filter(|speed| *speed > 0)
            .map(|speed| speed as u64);
        let duplex = ctx
            .read(&format!("{base}/duplex"))
            .filter(|value| value != "unknown");
        let driver = util::symlink_basename(path.join("device/driver"));
        let kind = interface_kind(ctx, name);
        let mut ipv4_addresses = ipv4.get(name).cloned().unwrap_or_default();
        let mut ipv6_addresses = ipv6.get(name).cloned().unwrap_or_default();
        ipv4_addresses.sort();
        ipv6_addresses.sort();
        ipv4_addresses
            .iter_mut()
            .for_each(|address| *address = ctx.privacy.ip(address.clone()));
        ipv6_addresses
            .iter_mut()
            .for_each(|address| *address = ctx.privacy.ip(address.clone()));

        let gateway: Vec<String> = routes
            .iter()
            .filter(|route| {
                route.prefix == 0 && route.interface == name && route.gateway != "0.0.0.0"
            })
            .map(|route| ctx.privacy.ip(route.gateway.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        networks.push(NetworkInfo {
            name: name.to_string(),
            mac,
            state,
            kind,
            mtu,
            speed_mbps,
            duplex,
            driver,
            ipv4: ipv4_addresses,
            ipv6: ipv6_addresses,
            gateway,
            rx_bytes: stat(ctx, &base, "rx_bytes"),
            tx_bytes: stat(ctx, &base, "tx_bytes"),
            rx_errors: stat(ctx, &base, "rx_errors"),
            tx_errors: stat(ctx, &base, "tx_errors"),
            rx_dropped: stat(ctx, &base, "rx_dropped"),
            tx_dropped: stat(ctx, &base, "tx_dropped"),
            wireless: wireless.get(name).cloned(),
        });
    }

    networks.sort_by(|left, right| left.name.cmp(&right.name));
    networks
}

fn stat(ctx: &Context, base: &str, name: &str) -> u64 {
    ctx.read_u64(&format!("{base}/statistics/{name}"))
        .unwrap_or(0)
}

fn interface_kind(ctx: &Context, name: &str) -> String {
    if name == "lo" {
        return "loopback".to_string();
    }
    let base = format!("/sys/class/net/{name}");
    if ctx.path(&format!("{base}/wireless")).exists()
        || ctx.path(&format!("{base}/phy80211")).exists()
    {
        return "wifi".to_string();
    }
    const VIRTUAL_PREFIXES: [&str; 21] = [
        "veth",
        "docker",
        "br-",
        "virbr",
        "vmnet",
        "tun",
        "tap",
        "wg",
        "tailscale",
        "ppp",
        "bond",
        "team",
        "can",
        "dummy",
        "vxlan",
        "ip6tnl",
        "sit",
        "gre",
        "zt",
        "nebula",
        "lxc",
    ];
    if VIRTUAL_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
    {
        return "virtual".to_string();
    }
    "ethernet".to_string()
}

fn routes(ctx: &Context) -> Arc<Vec<Route>> {
    ctx.cached("linux.routes", || {
        let Some(text) = ctx.read("/proc/net/route") else {
            return Vec::new();
        };
        parse_routes(&text)
    })
}

fn parse_routes(text: &str) -> Vec<Route> {
    let mut routes = Vec::new();
    for line in text.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 8 {
            continue;
        }
        let Some(destination) = parse_route_hex(fields[1]) else {
            continue;
        };
        let Some(mask) = parse_route_hex(fields[7]) else {
            continue;
        };
        let prefix = mask.leading_ones() as u8;
        routes.push(Route {
            destination: destination & mask,
            prefix,
            gateway: format_ipv4(parse_route_hex(fields[2]).unwrap_or(0)),
            interface: fields[0].to_string(),
        });
    }
    routes
}

fn parse_route_hex(value: &str) -> Option<u32> {
    let value = u32::from_str_radix(value, 16).ok()?;
    Some(value.swap_bytes())
}

fn format_ipv4(value: u32) -> String {
    Ipv4Addr::from(value).to_string()
}

fn ipv4_by_interface(ctx: &Context, routes: &[Route]) -> HashMap<String, Vec<String>> {
    if let Some(text) = inventory::run_command("ip", &["-o", "-4", "addr", "show"]) {
        let addresses = parse_ipv4_addresses(&text);
        if !addresses.is_empty() {
            return addresses;
        }
    }

    // Fallback for systems without iproute2/toybox ip. fib_trie does not
    // associate an address with an interface, so routes are used as a
    // best-effort approximation when two interfaces share a subnet.
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    let Some(text) = ctx.read("/proc/net/fib_trie") else {
        return result;
    };
    for address in parse_fib_trie(&text) {
        let value = u32::from(address);
        let route = routes
            .iter()
            .filter(|route| route.prefix > 0 && route.prefix <= 32)
            .filter(|route| {
                let mask = if route.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - route.prefix)
                };
                value & mask == route.destination
            })
            .max_by_key(|route| route.prefix);
        let Some(route) = route else {
            if address.is_loopback() {
                result
                    .entry("lo".to_string())
                    .or_default()
                    .push(address.to_string());
            }
            continue;
        };
        result
            .entry(route.interface.clone())
            .or_default()
            .push(address.to_string());
    }
    result.values_mut().for_each(|addresses| {
        addresses.sort();
        addresses.dedup();
    });
    result
}

fn parse_ipv4_addresses(text: &str) -> HashMap<String, Vec<String>> {
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 || fields.get(2) != Some(&"inet") {
            continue;
        }
        let interface = fields[1].split('@').next().unwrap_or("");
        let address = fields[3].split('/').next().unwrap_or("");
        if interface.is_empty() || address.parse::<Ipv4Addr>().is_err() {
            continue;
        }
        result
            .entry(interface.to_string())
            .or_default()
            .push(address.to_string());
    }
    result.values_mut().for_each(|addresses| {
        addresses.sort();
        addresses.dedup();
    });
    result
}

fn parse_fib_trie(text: &str) -> Vec<Ipv4Addr> {
    let mut addresses = Vec::new();
    let mut candidate: Option<Ipv4Addr> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("|-- ") {
            candidate = rest.trim().parse::<Ipv4Addr>().ok();
            continue;
        }
        if trimmed.starts_with("/32") && trimmed.contains("host LOCAL") {
            if let Some(address) = candidate.take() {
                addresses.push(address);
            }
        } else if trimmed.starts_with('/') {
            candidate = None;
        }
    }
    addresses.sort();
    addresses.dedup();
    addresses
}

fn ipv6_by_interface(ctx: &Context) -> HashMap<String, Vec<String>> {
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    let Some(text) = ctx.read("/proc/net/if_inet6") else {
        return result;
    };
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }
        let Some(address) = parse_ipv6_hex(fields[0]) else {
            continue;
        };
        let interface = fields[5];
        let rendered = if address.is_unicast_link_local() {
            format!("{address}%{interface}")
        } else {
            address.to_string()
        };
        result
            .entry(interface.to_string())
            .or_default()
            .push(rendered);
    }
    result.values_mut().for_each(|addresses| {
        addresses.sort();
        addresses.dedup();
    });
    result
}

fn parse_ipv6_hex(value: &str) -> Option<Ipv6Addr> {
    if value.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 16];
    for (index, chunk) in value.as_bytes().chunks(2).enumerate() {
        let text = std::str::from_utf8(chunk).ok()?;
        bytes[index] = u8::from_str_radix(text, 16).ok()?;
    }
    Some(Ipv6Addr::from(bytes))
}

fn wireless_info(ctx: &Context) -> BTreeMap<String, WirelessInfo> {
    ctx.read("/proc/net/wireless")
        .map(|text| parse_wireless(&text))
        .unwrap_or_default()
}

fn parse_wireless(text: &str) -> BTreeMap<String, WirelessInfo> {
    let mut result = BTreeMap::new();
    for line in text.lines().skip(2) {
        let Some((interface, rest)) = line.split_once(':') else {
            continue;
        };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if fields.len() < 3 {
            continue;
        }
        let parse = |value: &str| value.trim_end_matches('.').parse::<f64>().ok();
        result.insert(
            interface.trim().to_string(),
            WirelessInfo {
                quality: parse(fields[1]).map(|value| value.max(0.0) as u32),
                signal_dbm: parse(fields[2])
                    .filter(|value| *value < 0.0 && *value > -200.0)
                    .map(|value| value as i32),
                noise_dbm: fields
                    .get(3)
                    .and_then(|value| parse(value))
                    .filter(|value| *value < 0.0 && *value > -200.0)
                    .map(|value| value as i32),
            },
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fib_trie_local_addresses() {
        let text = "Main:\n  +-- 192.0.2.0/24 2 0 2\n     |-- 192.0.2.0\n        /24 link UNICAST\nLocal:\n  +-- 127.0.0.0/8 2 0 2\n     |-- 127.0.0.1\n        /32 host LOCAL\n     |-- 192.0.2.5\n        /32 host LOCAL\n";
        let addresses = parse_fib_trie(text);
        assert_eq!(
            addresses,
            vec![Ipv4Addr::new(127, 0, 0, 1), Ipv4Addr::new(192, 0, 2, 5)]
        );
    }

    #[test]
    fn parses_routes() {
        let text = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\nwlan0\t000200C0\t010200C0\t0003\t0\t0\t600\t00FFFFFF\t0\t0\t0\n";
        let routes = parse_routes(text);
        assert_eq!(routes.len(), 1);
        assert_eq!(routes[0].interface, "wlan0");
        assert_eq!(
            routes[0].destination,
            u32::from(Ipv4Addr::new(192, 0, 2, 0))
        );
        assert_eq!(routes[0].prefix, 24);
        assert_eq!(routes[0].gateway, "192.0.2.1");
    }

    #[test]
    fn parses_ipv6() {
        let address = parse_ipv6_hex("fe800000000000000000000000000001").unwrap();
        assert!(address.is_unicast_link_local());
        assert_eq!(address.to_string(), "fe80::1");
    }

    #[test]
    fn parses_ipv4_addresses_with_interfaces() {
        let text = "1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever\n2: wlp0s20f3    inet 192.0.2.10/24 brd 192.0.2.255 scope global wlp0s20f3\\       valid_lft 1sec\n3: enp0s13f0u3    inet 192.0.2.11/24 brd 192.0.2.255 scope global enp0s13f0u3\\       valid_lft 1sec\n";
        let map = parse_ipv4_addresses(text);
        assert_eq!(map.get("lo"), Some(&vec!["127.0.0.1".to_string()]));
        assert_eq!(map.get("wlp0s20f3"), Some(&vec!["192.0.2.10".to_string()]));
        assert_eq!(
            map.get("enp0s13f0u3"),
            Some(&vec!["192.0.2.11".to_string()])
        );
    }

    #[test]
    fn parses_wireless_and_ignores_noise_sentinel() {
        let text = "Inter-| sta-|   Quality        |   Discarded packets\n face | tus | link level noise | ...\nwlan0: 0000   29.  -81.  -256  0  0\n";
        let map = parse_wireless(text);
        let wireless = map.get("wlan0").unwrap();
        assert_eq!(wireless.quality, Some(29));
        assert_eq!(wireless.signal_dbm, Some(-81));
        assert_eq!(wireless.noise_dbm, None);
    }
}
