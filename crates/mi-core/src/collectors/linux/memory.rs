//! RAM, swap and NUMA information.

use std::collections::HashMap;

use crate::context::Context;
use crate::error::Result;
use crate::model::{MemoryInfo, NumaNode, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;

pub struct MemoryCollector;

impl Collector for MemoryCollector {
    fn id(&self) -> &'static str {
        "linux.memory"
    }

    fn sections(&self) -> Sections {
        Sections::MEMORY
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.memory = collect(ctx);
        Ok(())
    }
}

fn collect(ctx: &Context) -> Option<MemoryInfo> {
    let text = ctx.read("/proc/meminfo")?;
    let values = parse_meminfo(&text);
    let total = *values.get("memtotal")?;
    if total == 0 {
        return None;
    }
    let free = values.get("memfree").copied().unwrap_or(0);
    let buffers = values.get("buffers").copied().unwrap_or(0);
    let cached = values.get("cached").copied().unwrap_or(0)
        + values.get("sreclaimable").copied().unwrap_or(0);
    let available = values
        .get("memavailable")
        .copied()
        .unwrap_or_else(|| free.saturating_add(buffers).saturating_add(cached));
    let swap_total = values.get("swaptotal").copied().unwrap_or(0);
    let swap_free = values.get("swapfree").copied().unwrap_or(0);

    Some(MemoryInfo {
        total_bytes: total,
        available_bytes: available,
        free_bytes: free,
        used_bytes: total.saturating_sub(available),
        cached_bytes: Some(cached),
        buffers_bytes: Some(buffers),
        percent_used: util::percent(total.saturating_sub(available), total),
        swap_total_bytes: swap_total,
        swap_free_bytes: swap_free,
        swap_used_bytes: swap_total.saturating_sub(swap_free),
        modules: Vec::new(),
        numa: numa_nodes(ctx),
    })
}

/// Parse `/proc/meminfo` to bytes.
pub fn parse_meminfo(text: &str) -> HashMap<String, u64> {
    let mut values = HashMap::new();
    for line in text.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let Some(value) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
            continue;
        };
        let multiplier = match parts.next() {
            Some("kB") => 1024,
            Some("MB") => 1024 * 1024,
            Some("GB") => 1024 * 1024 * 1024,
            _ => 1,
        };
        values.insert(
            key.trim().to_ascii_lowercase(),
            value.saturating_mul(multiplier),
        );
    }
    values
}

fn numa_nodes(ctx: &Context) -> Vec<NumaNode> {
    let mut nodes = Vec::new();
    for path in util::list_dir(ctx.path("/sys/devices/system/node")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(id) = name
            .strip_prefix("node")
            .and_then(|id| id.parse::<u32>().ok())
        else {
            continue;
        };
        let base = format!("/sys/devices/system/node/{name}");
        let meminfo = ctx.read(&format!("{base}/meminfo")).unwrap_or_default();
        let mut total = None;
        let mut free = None;
        for line in meminfo.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            for (index, field) in fields.iter().enumerate() {
                if *field == "MemTotal:" {
                    total = fields
                        .get(index + 1)
                        .and_then(|value| value.parse::<u64>().ok())
                        .map(|value| value.saturating_mul(1024));
                } else if *field == "MemFree:" {
                    free = fields
                        .get(index + 1)
                        .and_then(|value| value.parse::<u64>().ok())
                        .map(|value| value.saturating_mul(1024));
                }
            }
        }
        nodes.push(NumaNode {
            id,
            total_bytes: total,
            free_bytes: free,
            cpus: ctx.read(&format!("{base}/cpulist")),
        });
    }
    nodes.sort_by_key(|node| node.id);
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meminfo() {
        let values = parse_meminfo(
            "MemTotal:       16384 kB\nMemFree:         2048 kB\nMemAvailable:    8192 kB\nSwapTotal:           0 kB\n",
        );
        assert_eq!(values.get("memtotal"), Some(&(16_384 * 1024)));
        assert_eq!(values.get("memavailable"), Some(&(8_192 * 1024)));
        assert_eq!(values.get("swaptotal"), Some(&0));
    }
}
