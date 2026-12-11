//! Shared, cached Linux inventory helpers.
//!
//! Everything here reads `/proc` and `/sys`. Commands are only used for the
//! fixed, read-only helpers `df`, `getprop` (Android) and `param` (OpenHarmony).

use std::collections::{BTreeMap, HashMap};
use std::process::{Command, Stdio};
use std::sync::Arc;

use crate::context::Context;
use crate::hwdb;
use crate::util;

/// One entry from `/proc/mounts`.
#[derive(Clone, Debug, Default)]
pub struct MountEntry {
    pub source: String,
    pub mount_point: String,
    pub fs_type: String,
    pub read_only: bool,
}

/// One filesystem usage row from `df`.
#[derive(Clone, Debug, Default)]
pub struct DfEntry {
    pub mount_point: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub percent_used: Option<f32>,
}

/// A PCI function and its driver binding state.
#[derive(Clone, Debug, Default)]
pub struct PciDevice {
    pub address: String,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class: u8,
    pub subclass: u8,
    pub prog_if: u8,
    pub revision: Option<u8>,
    pub subsystem_vendor: Option<u16>,
    pub subsystem_device: Option<u16>,
    pub vendor_name: Option<String>,
    pub device_name: Option<String>,
    pub class_name: String,
    pub driver: Option<String>,
    pub driver_version: Option<String>,
    pub modalias: Option<String>,
    pub numa_node: Option<i64>,
    pub irq: Option<u64>,
    pub enable: Option<bool>,
    pub runtime_status: Option<String>,
    pub current_link_speed: Option<String>,
    pub current_link_width: Option<u64>,
    pub max_link_speed: Option<String>,
    pub max_link_width: Option<u64>,
    pub aer_errors: u64,
    pub identified: Option<bool>,
}

impl PciDevice {
    pub fn status(&self) -> &'static str {
        if self.driver.is_none() {
            crate::model::device_status::UNBOUND
        } else if self.runtime_status.as_deref() == Some("error") {
            crate::model::device_status::ERROR
        } else if self.enable == Some(false) {
            crate::model::device_status::DISABLED
        } else {
            crate::model::device_status::OK
        }
    }

    pub fn name(&self) -> Option<String> {
        self.device_name
            .clone()
            .or_else(|| self.vendor_name.clone())
            .or_else(|| {
                Some(format!(
                    "PCI device {:04x}:{:04x}",
                    self.vendor_id, self.device_id
                ))
            })
    }

    pub fn hardware_id(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.device_id)
    }
}

/// A USB interface and its driver.
#[derive(Clone, Debug, Default)]
pub struct UsbInterface {
    pub path: String,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    pub driver: Option<String>,
}

/// A USB device.
#[derive(Clone, Debug, Default)]
pub struct UsbDevice {
    pub path: String,
    pub bus: Option<u64>,
    pub device: Option<u64>,
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial: Option<String>,
    pub device_class: u8,
    pub speed_mbps: Option<u64>,
    pub version: Option<String>,
    pub max_power: Option<String>,
    pub interfaces: Vec<UsbInterface>,
    pub driver: Option<String>,
    pub driver_version: Option<String>,
    pub identified: Option<bool>,
}

impl UsbDevice {
    pub fn status(&self) -> &'static str {
        if self.interfaces.is_empty() {
            if self.driver.is_some() {
                crate::model::device_status::OK
            } else {
                crate::model::device_status::UNBOUND
            }
        } else if self
            .interfaces
            .iter()
            .all(|interface| interface.driver.is_none())
        {
            crate::model::device_status::UNBOUND
        } else {
            crate::model::device_status::OK
        }
    }

    pub fn name(&self) -> String {
        self.product
            .clone()
            .or_else(|| self.manufacturer.clone())
            .or_else(|| hwdb::usb_vendor_name(self.vendor_id))
            .unwrap_or_else(|| format!("USB device {:04x}:{:04x}", self.vendor_id, self.product_id))
    }

    pub fn hardware_id(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.product_id)
    }

    pub fn class_name(&self) -> &'static str {
        if self.device_class != 0 {
            hwdb::usb_class_name(self.device_class)
        } else if let Some(interface) = self.interfaces.first() {
            hwdb::usb_class_name(interface.class)
        } else {
            "Unknown"
        }
    }
}

/// A platform or ACPI device.
#[derive(Clone, Debug, Default)]
pub struct PlatformDevice {
    pub name: String,
    pub bus: String,
    pub driver: Option<String>,
    pub modalias: Option<String>,
    pub hid: Option<String>,
    pub uid: Option<String>,
}

impl PlatformDevice {
    pub fn id(&self) -> String {
        format!("{}:{}", self.bus, self.name)
    }
}

/// Cached `/proc/mounts` entries.
pub fn mounts(ctx: &Context) -> Arc<Vec<MountEntry>> {
    ctx.cached("linux.mounts", || {
        ctx.read("/proc/mounts")
            .map(|text| parse_mounts(&text))
            .unwrap_or_default()
    })
}

/// Cached, non-fatal filesystem usage from `df`.
///
/// A plain `df -P -k` omits some bind mounts (for example btrfs subvolume
/// bind mounts). For real mounts that are missing, a second `df` call is
/// made with the mount points as explicit arguments.
pub fn disk_usage(ctx: &Context) -> Arc<Vec<DfEntry>> {
    ctx.cached("linux.df", || {
        let mut entries = query_df();
        let present: std::collections::HashSet<String> = entries
            .iter()
            .map(|entry| entry.mount_point.clone())
            .collect();
        let missing: Vec<String> = mounts(ctx)
            .iter()
            .filter(|mount| !util::is_pseudo_fs(&mount.fs_type))
            .filter(|mount| !present.contains(&mount.mount_point))
            .map(|mount| mount.mount_point.clone())
            .collect();
        for chunk in missing.chunks(32) {
            entries.extend(query_df_paths(chunk));
        }
        entries.sort_by(|left, right| left.mount_point.cmp(&right.mount_point));
        entries.dedup_by(|left, right| left.mount_point == right.mount_point);
        entries
    })
}

/// Cached PCI inventory.
pub fn pci_devices(ctx: &Context) -> Arc<Vec<PciDevice>> {
    ctx.cached("linux.pci", || read_pci(ctx))
}

/// Cached USB inventory.
pub fn usb_devices(ctx: &Context) -> Arc<Vec<UsbDevice>> {
    ctx.cached("linux.usb", || read_usb(ctx))
}

/// Cached platform bus devices.
pub fn platform_devices(ctx: &Context) -> Arc<Vec<PlatformDevice>> {
    ctx.cached("linux.platform", || {
        read_platform(ctx, "/sys/bus/platform/devices", "platform", usize::MAX)
    })
}

/// Cached ACPI devices.
pub fn acpi_devices(ctx: &Context) -> Arc<Vec<PlatformDevice>> {
    ctx.cached("linux.acpi", || {
        read_platform(ctx, "/sys/bus/acpi/devices", "acpi", usize::MAX)
    })
}

/// Read a driver module version from sysfs.
pub fn driver_version(ctx: &Context, driver: &str) -> Option<String> {
    if driver.is_empty() {
        return None;
    }
    ctx.read(&format!("/sys/module/{driver}/version"))
        .map(|version| util::sanitize_line(&version))
        .filter(|version| !version.is_empty())
}

/// Read the DMI field, if the machine exposes one.
#[cfg(not(any(target_os = "android", target_env = "ohos")))]
pub fn dmi(ctx: &Context, field: &str) -> Option<String> {
    ctx.read(&format!("/sys/class/dmi/id/{field}"))
        .filter(|value| !value.eq_ignore_ascii_case("none"))
        .filter(|value| !value.eq_ignore_ascii_case("to be filled by o.e.m."))
}

/// `/etc/os-release` as key/value pairs.
#[cfg(not(any(target_os = "android", target_env = "ohos")))]
pub fn os_release(ctx: &Context) -> Arc<HashMap<String, String>> {
    ctx.cached("linux.os_release", || {
        let mut map = HashMap::new();
        if let Some(text) = ctx
            .read("/etc/os-release")
            .or_else(|| ctx.read("/usr/lib/os-release"))
        {
            for line in text.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                let value = value
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_string();
                if !value.is_empty() {
                    map.insert(key.trim().to_string(), value);
                }
            }
        }
        map
    })
}

/// Android system properties, empty on other targets.
#[cfg(target_os = "android")]
pub fn android_properties(ctx: &Context) -> Arc<HashMap<String, String>> {
    ctx.cached("linux.android_props", || {
        #[allow(unused_mut)]
        let mut map = HashMap::new();
        #[cfg(target_os = "android")]
        if let Some(output) = run_command("getprop", &[]) {
            for line in output.lines() {
                let line = line.trim();
                let Some(rest) = line.strip_prefix('[') else {
                    continue;
                };
                let Some((key, rest)) = rest.split_once("]: [") else {
                    continue;
                };
                let value = rest.trim_end_matches(']');
                if !value.is_empty() {
                    map.insert(key.to_string(), value.to_string());
                }
            }
        }
        map
    })
}

/// OpenHarmony system parameters, empty on other targets.
#[cfg(target_env = "ohos")]
pub fn ohos_parameters(ctx: &Context) -> Arc<HashMap<String, String>> {
    ctx.cached("linux.ohos_params", || {
        #[allow(unused_mut)]
        let mut map = HashMap::new();
        #[cfg(target_env = "ohos")]
        for key in [
            "const.product.model",
            "const.product.name",
            "const.product.brand",
            "const.product.manufacturer",
            "const.product.software.version",
            "const.product.hardware.version",
            "const.product.devicetype",
            "const.ohos.apiversion",
            "const.ohos.fullname",
        ] {
            if let Some(value) = run_command("param", &["get", key]) {
                let value = value.trim().to_string();
                if !value.is_empty() {
                    map.insert(key.to_string(), value);
                }
            }
        }
        map
    })
}

/// Run a fixed, read-only helper command. No shell and no user input is used.
pub fn run_command(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

fn parse_mounts(text: &str) -> Vec<MountEntry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 {
            continue;
        }
        let options = fields[3];
        entries.push(MountEntry {
            source: fields[0].to_string(),
            mount_point: util::unescape_mount(fields[1]),
            fs_type: fields[2].to_string(),
            read_only: options.split(',').any(|option| option == "ro"),
        });
    }
    entries
}

fn query_df() -> Vec<DfEntry> {
    query_df_command(&[])
}

fn query_df_paths(paths: &[String]) -> Vec<DfEntry> {
    query_df_command(paths)
}

fn query_df_command(paths: &[String]) -> Vec<DfEntry> {
    let output = Command::new("df")
        .args(["-P", "-k"])
        .args(paths)
        .env("LC_ALL", "C")
        .env("LANG", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let text = match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        _ => match Command::new("df")
            .arg("-k")
            .args(paths)
            .env("LC_ALL", "C")
            .env("LANG", "C")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => {
                String::from_utf8_lossy(&output.stdout).into_owned()
            }
            _ => return Vec::new(),
        },
    };
    parse_df(&text)
}

fn parse_df(text: &str) -> Vec<DfEntry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            continue;
        }
        let count = fields.len();
        let mount_point = match fields.last() {
            Some(value) => util::unescape_mount(value),
            None => continue,
        };
        let percent_used = fields[count - 2].trim_end_matches('%').parse::<f32>().ok();
        let Some(free_kib) = fields[count - 3].parse::<u64>().ok() else {
            continue;
        };
        let Some(used_kib) = fields[count - 4].parse::<u64>().ok() else {
            continue;
        };
        let Some(total_kib) = fields[count - 5].parse::<u64>().ok() else {
            continue;
        };
        entries.push(DfEntry {
            mount_point,
            total_bytes: total_kib.saturating_mul(1024),
            used_bytes: used_kib.saturating_mul(1024),
            free_bytes: free_kib.saturating_mul(1024),
            percent_used,
        });
    }
    entries
}

fn read_pci(ctx: &Context) -> Vec<PciDevice> {
    let mut devices = Vec::new();
    for path in util::list_dir(ctx.path("/sys/bus/pci/devices")) {
        let Some(address) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let base = format!("/sys/bus/pci/devices/{address}");
        let vendor_id = ctx.read_hex_u32(&format!("{base}/vendor")).unwrap_or(0) as u16;
        let device_id = ctx.read_hex_u32(&format!("{base}/device")).unwrap_or(0) as u16;
        let class_code = ctx.read_hex_u32(&format!("{base}/class")).unwrap_or(0);
        let class = ((class_code >> 16) & 0xff) as u8;
        let subclass = ((class_code >> 8) & 0xff) as u8;
        let prog_if = (class_code & 0xff) as u8;
        let driver = util::symlink_basename(path.join("driver"));
        let runtime_status = ctx.read(&format!("{base}/power/runtime_status"));
        let enable = ctx
            .read_u64(&format!("{base}/enable"))
            .map(|value| value != 0);
        let subsystem_vendor = ctx
            .read_hex_u32(&format!("{base}/subsystem_vendor"))
            .map(|value| value as u16);
        let subsystem_device = ctx
            .read_hex_u32(&format!("{base}/subsystem_device"))
            .map(|value| value as u16);

        let identified = hwdb::pci_ids().map(|db| db.known_device(vendor_id, device_id));
        let mut properties = BTreeMap::new();
        if let Some(value) = ctx.read(&format!("{base}/modalias")) {
            properties.insert("modalias".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/current_link_speed")) {
            properties.insert("current_link_speed".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/current_link_width")) {
            properties.insert("current_link_width".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/max_link_speed")) {
            properties.insert("max_link_speed".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/max_link_width")) {
            properties.insert("max_link_width".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/numa_node")) {
            properties.insert("numa_node".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/irq")) {
            properties.insert("irq".to_string(), value);
        }
        if let Some(value) = ctx.read(&format!("{base}/enable")) {
            properties.insert("enable".to_string(), value);
        }

        devices.push(PciDevice {
            address: address.to_string(),
            vendor_id,
            device_id,
            class,
            subclass,
            prog_if,
            revision: ctx
                .read_u64(&format!("{base}/revision"))
                .map(|value| value as u8),
            subsystem_vendor,
            subsystem_device,
            vendor_name: hwdb::pci_vendor_name(vendor_id),
            device_name: hwdb::pci_device_name(vendor_id, device_id),
            class_name: hwdb::pci_class_name(class, subclass),
            driver_version: driver.as_deref().and_then(|name| driver_version(ctx, name)),
            driver,
            modalias: ctx.read(&format!("{base}/modalias")),
            numa_node: ctx.read_i64(&format!("{base}/numa_node")),
            irq: ctx.read_u64(&format!("{base}/irq")),
            enable,
            runtime_status,
            current_link_speed: ctx.read(&format!("{base}/current_link_speed")),
            current_link_width: ctx.read_u64(&format!("{base}/current_link_width")),
            max_link_speed: ctx.read(&format!("{base}/max_link_speed")),
            max_link_width: ctx.read_u64(&format!("{base}/max_link_width")),
            aer_errors: sum_aer(ctx, &base),
            identified,
        });
    }
    devices
}

fn sum_aer(ctx: &Context, base: &str) -> u64 {
    let mut total: u64 = 0;
    for file in ["aer_dev_correctable", "aer_dev_fatal", "aer_dev_nonfatal"] {
        let Some(text) = ctx.read(&format!("{base}/{file}")) else {
            continue;
        };
        for line in text.lines() {
            let Some(value) = line
                .split_whitespace()
                .filter_map(|part| part.parse::<u64>().ok())
                .next_back()
            else {
                continue;
            };
            total = total.saturating_add(value);
        }
    }
    total
}

fn read_usb(ctx: &Context) -> Vec<UsbDevice> {
    let mut devices = Vec::new();
    let entries = util::list_dir(ctx.path("/sys/bus/usb/devices"));
    for path in &entries {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.contains(':') {
            continue;
        }
        let base = format!("/sys/bus/usb/devices/{name}");
        let Some(vendor_id) = ctx.read_hex_u32(&format!("{base}/idVendor")) else {
            continue;
        };
        let product_id = ctx.read_hex_u32(&format!("{base}/idProduct")).unwrap_or(0) as u16;
        let mut interfaces = Vec::new();
        for interface_path in &entries {
            let Some(interface_name) = interface_path.file_name().and_then(|value| value.to_str())
            else {
                continue;
            };
            if !interface_name.starts_with(&format!("{name}:")) {
                continue;
            }
            let interface_base = format!("/sys/bus/usb/devices/{interface_name}");
            interfaces.push(UsbInterface {
                path: interface_name.to_string(),
                class: ctx
                    .read_hex_u32(&format!("{interface_base}/bInterfaceClass"))
                    .unwrap_or(0) as u8,
                subclass: ctx
                    .read_hex_u32(&format!("{interface_base}/bInterfaceSubClass"))
                    .unwrap_or(0) as u8,
                protocol: ctx
                    .read_hex_u32(&format!("{interface_base}/bInterfaceProtocol"))
                    .unwrap_or(0) as u8,
                driver: util::symlink_basename(interface_path.join("driver")),
            });
        }
        interfaces.sort_by(|left, right| left.path.cmp(&right.path));
        let driver = interfaces
            .iter()
            .find_map(|interface| interface.driver.clone())
            .or_else(|| util::symlink_basename(path.join("driver")));
        let driver_version = driver.as_deref().and_then(|name| driver_version(ctx, name));
        let speed_mbps = ctx
            .read_f64(&format!("{base}/speed"))
            .map(|speed| speed.round() as u64);
        let identified = hwdb::usb_ids().map(|db| db.known_device(vendor_id as u16, product_id));

        devices.push(UsbDevice {
            path: name.to_string(),
            bus: ctx.read_u64(&format!("{base}/busnum")),
            device: ctx.read_u64(&format!("{base}/devnum")),
            vendor_id: vendor_id as u16,
            product_id,
            manufacturer: ctx.read(&format!("{base}/manufacturer")),
            product: ctx.read(&format!("{base}/product")),
            serial: ctx.read(&format!("{base}/serial")),
            device_class: ctx
                .read_hex_u32(&format!("{base}/bDeviceClass"))
                .unwrap_or(0) as u8,
            speed_mbps,
            version: ctx.read(&format!("{base}/version")),
            max_power: ctx.read(&format!("{base}/bMaxPower")),
            interfaces,
            driver,
            driver_version,
            identified,
        });
    }
    devices
}

fn read_platform(ctx: &Context, base: &str, bus: &str, limit: usize) -> Vec<PlatformDevice> {
    let mut devices = Vec::new();
    for path in util::list_dir(ctx.path(base)).into_iter().take(limit) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let entry = format!("{base}/{name}");
        devices.push(PlatformDevice {
            name: name.to_string(),
            bus: bus.to_string(),
            driver: util::symlink_basename(path.join("driver")),
            modalias: ctx.read(&format!("{entry}/modalias")),
            hid: ctx.read(&format!("{entry}/hid")),
            uid: ctx.read(&format!("{entry}/uid")),
        });
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mounts() {
        let text = "/dev/sda1 / ext4 rw,relatime 0 0\ntmpfs /tmp tmpfs rw,nosuid 0 0\n";
        let mounts = parse_mounts(text);
        assert_eq!(mounts.len(), 2);
        assert_eq!(mounts[0].mount_point, "/");
        assert!(!mounts[0].read_only);
        assert_eq!(mounts[1].fs_type, "tmpfs");
    }

    #[test]
    fn parses_df() {
        let text = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/nvme0n1p2 100000 40000 55000 43% /\n/dev/sda 1000 900 100 90% /mnt/My\\040Disk\n";
        let entries = parse_df(text);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].total_bytes, 100_000 * 1024);
        assert_eq!(entries[0].free_bytes, 55_000 * 1024);
        assert_eq!(entries[0].percent_used, Some(43.0));
        assert_eq!(entries[1].mount_point, "/mnt/My Disk");
    }
}
