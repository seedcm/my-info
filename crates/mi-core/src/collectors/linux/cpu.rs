//! Processor model, topology, frequencies, caches and utilisation.

use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

use crate::context::Context;
use crate::error::Result;
use crate::model::{CacheInfo, CoreInfo, CpuInfo, Report};
use crate::sections::Sections;

use super::Collector;

pub struct CpuCollector;

impl Collector for CpuCollector {
    fn id(&self) -> &'static str {
        "linux.cpu"
    }

    fn sections(&self) -> Sections {
        Sections::CPU
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.cpu = Some(collect(ctx));
        Ok(())
    }
}

fn collect(ctx: &Context) -> CpuInfo {
    let cpuinfo_text = ctx.read("/proc/cpuinfo").unwrap_or_default();
    let blocks = parse_cpuinfo(&cpuinfo_text);
    let processor_blocks: Vec<&HashMap<String, String>> = blocks
        .iter()
        .filter(|block| block.contains_key("processor"))
        .collect();
    let all_blocks: Vec<&HashMap<String, String>> = blocks.iter().collect();

    let (cores, sysfs_logical, physical_cores, sockets) = read_sysfs_cores(ctx);
    let logical_cores = if sysfs_logical > 0 {
        sysfs_logical
    } else if !processor_blocks.is_empty() {
        processor_blocks.len()
    } else {
        1
    };

    const MODEL_KEYS: &[&str] = &["model name", "hardware", "cpu model", "machine", "cpu"];
    let model = first_value(&processor_blocks, MODEL_KEYS)
        .or_else(|| first_value(&all_blocks, MODEL_KEYS))
        .or_else(|| {
            first_value(&processor_blocks, &["processor"])
                .filter(|value| !value.chars().all(|ch| ch.is_ascii_digit()))
        });
    let vendor = first_value(
        &processor_blocks,
        &["vendor_id", "cpu implementer", "vendor"],
    )
    .map(|vendor| arm_implementer_name(&vendor).unwrap_or(vendor));
    let microcode = first_value(&processor_blocks, &["microcode"]);
    let flags = first_value(&processor_blocks, &["flags", "features"])
        .map(|value| selected_features(&value))
        .unwrap_or_default();
    let cpuinfo_mhz: Vec<Option<u64>> = processor_blocks
        .iter()
        .map(|block| block.get("cpu mhz").and_then(|value| parse_mhz(value)))
        .collect();

    let mut cores = cores;
    if cores.is_empty() {
        for (index, mhz) in cpuinfo_mhz.iter().enumerate() {
            cores.push(CoreInfo {
                id: index,
                core_id: processor_blocks
                    .get(index)
                    .and_then(|block| block.get("core id"))
                    .and_then(|value| value.parse().ok()),
                package_id: processor_blocks
                    .get(index)
                    .and_then(|block| block.get("physical id"))
                    .and_then(|value| value.parse().ok()),
                current_mhz: *mhz,
                online: true,
            });
        }
    }

    for core in &mut cores {
        if core.current_mhz.is_none() {
            core.current_mhz = cpuinfo_mhz.get(core.id).copied().flatten();
        }
    }

    let physical_from_cpuinfo = physical_ids(&processor_blocks);
    let physical_cores = physical_cores.or(physical_from_cpuinfo);
    let sockets = sockets.or_else(|| socket_count(&processor_blocks));

    let current_mhz: Vec<u64> = cores
        .iter()
        .filter(|core| core.online)
        .filter_map(|core| core.current_mhz)
        .collect();
    let max_mhz = max_frequency(ctx)
        .or_else(|| current_mhz.iter().copied().max())
        .or_else(|| cpuinfo_mhz.iter().flatten().copied().max());

    CpuInfo {
        model,
        vendor,
        architecture: std::env::consts::ARCH.to_string(),
        physical_cores,
        logical_cores,
        sockets,
        max_mhz,
        current_mhz,
        usage_percent: sample_usage(ctx),
        load_average: load_average(ctx),
        cache: caches(ctx),
        features: flags,
        microcode,
        cores,
    }
}

/// Parse `/proc/cpuinfo` into one map per block.
pub fn parse_cpuinfo(text: &str) -> Vec<HashMap<String, String>> {
    let mut blocks = Vec::new();
    let mut current: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if !key.is_empty() && !value.is_empty() {
            current.entry(key).or_insert_with(|| value.to_string());
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

fn first_value(blocks: &[&HashMap<String, String>], keys: &[&str]) -> Option<String> {
    for block in blocks {
        for key in keys {
            if let Some(value) = block.get(*key) {
                if !value.is_empty() {
                    return Some(value.clone());
                }
            }
        }
    }
    None
}

fn parse_mhz(value: &str) -> Option<u64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| *value > 0.0)
        .map(|value| value.round() as u64)
}

fn read_sysfs_cores(ctx: &Context) -> (Vec<CoreInfo>, usize, Option<usize>, Option<usize>) {
    let mut cores = Vec::new();
    let mut physical: BTreeSet<(u64, u64)> = BTreeSet::new();
    let mut packages: BTreeSet<u64> = BTreeSet::new();
    for path in util_dir(ctx, "/sys/devices/system/cpu") {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(index) = cpu_index(name) else {
            continue;
        };
        let base = format!("/sys/devices/system/cpu/{name}");
        let online = ctx
            .read_u64(&format!("{base}/online"))
            .map(|value| value != 0)
            .unwrap_or(true);
        let core_id = ctx.read_u64(&format!("{base}/topology/core_id"));
        let package_id = ctx.read_u64(&format!("{base}/topology/physical_package_id"));
        let current_mhz = ctx
            .read_u64(&format!("{base}/cpufreq/scaling_cur_freq"))
            .map(|khz| khz / 1000);
        if let (Some(core_id), Some(package_id)) = (core_id, package_id) {
            physical.insert((package_id, core_id));
        }
        if let Some(package_id) = package_id {
            packages.insert(package_id);
        }
        cores.push(CoreInfo {
            id: index,
            core_id,
            package_id,
            current_mhz,
            online,
        });
    }
    cores.sort_by_key(|core| core.id);
    let physical_cores = if physical.is_empty() {
        None
    } else {
        Some(physical.len())
    };
    let sockets = if packages.is_empty() {
        None
    } else {
        Some(packages.len())
    };
    let logical = cores.len();
    (cores, logical, physical_cores, sockets)
}

fn util_dir(ctx: &Context, path: &str) -> Vec<std::path::PathBuf> {
    crate::util::list_dir(ctx.path(path))
}

fn cpu_index(name: &str) -> Option<usize> {
    let rest = name.strip_prefix("cpu")?;
    if rest.is_empty() || !rest.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

fn physical_ids(blocks: &[&HashMap<String, String>]) -> Option<usize> {
    let mut pairs = BTreeSet::new();
    for block in blocks {
        if let (Some(package), Some(core)) = (
            block
                .get("physical id")
                .and_then(|value| value.parse::<u64>().ok()),
            block
                .get("core id")
                .and_then(|value| value.parse::<u64>().ok()),
        ) {
            pairs.insert((package, core));
        }
    }
    if pairs.is_empty() {
        None
    } else {
        Some(pairs.len())
    }
}

fn socket_count(blocks: &[&HashMap<String, String>]) -> Option<usize> {
    let packages: BTreeSet<u64> = blocks
        .iter()
        .filter_map(|block| {
            block
                .get("physical id")
                .and_then(|value| value.parse().ok())
        })
        .collect();
    if packages.is_empty() {
        None
    } else {
        Some(packages.len())
    }
}

fn max_frequency(ctx: &Context) -> Option<u64> {
    let mut maximum = 0;
    for path in util_dir(ctx, "/sys/devices/system/cpu") {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if cpu_index(name).is_none() {
            continue;
        }
        let base = format!("/sys/devices/system/cpu/{name}");
        for file in ["cpufreq/cpuinfo_max_freq", "cpufreq/scaling_max_freq"] {
            if let Some(khz) = ctx.read_u64(&format!("{base}/{file}")) {
                maximum = maximum.max(khz / 1000);
            }
        }
    }
    if maximum > 0 { Some(maximum) } else { None }
}

fn caches(ctx: &Context) -> Vec<CacheInfo> {
    let mut caches = Vec::new();
    let mut seen = BTreeSet::new();
    let Some(cpu) = util_dir(ctx, "/sys/devices/system/cpu")
        .into_iter()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .and_then(cpu_index)
                .is_some()
        })
    else {
        return caches;
    };
    let Some(cpu_name) = cpu.file_name().and_then(|name| name.to_str()) else {
        return caches;
    };
    for index in util_dir(ctx, &format!("/sys/devices/system/cpu/{cpu_name}/cache")) {
        let Some(name) = index.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let base = format!("/sys/devices/system/cpu/{cpu_name}/cache/{name}");
        let level = ctx
            .read_u64(&format!("{base}/level"))
            .map(|value| value as u32);
        let kind = ctx.read(&format!("{base}/type"));
        let size_bytes = ctx
            .read(&format!("{base}/size"))
            .and_then(|value| parse_cache_size(&value));
        if let (None, None, None) = (level, kind.as_ref(), size_bytes) {
            continue;
        }
        if seen.insert((level, kind.clone(), size_bytes)) {
            caches.push(CacheInfo {
                level,
                kind,
                size_bytes,
            });
        }
    }
    caches.sort_by(|left, right| {
        left.level
            .cmp(&right.level)
            .then_with(|| left.kind.cmp(&right.kind))
    });
    caches
}

fn parse_cache_size(value: &str) -> Option<u64> {
    let value = value.trim();
    let (number, suffix) = value.split_at(value.len().saturating_sub(1));
    let multiplier = match suffix {
        "K" | "k" => 1024,
        "M" | "m" => 1024 * 1024,
        "G" | "g" => 1024 * 1024 * 1024,
        _ => 1,
    };
    let number = if multiplier == 1 { value } else { number };
    number
        .parse::<f64>()
        .ok()
        .map(|value| (value * multiplier as f64) as u64)
}

fn load_average(ctx: &Context) -> Vec<f32> {
    let Some(text) = ctx.read("/proc/loadavg") else {
        return Vec::new();
    };
    text.split_whitespace()
        .take(3)
        .filter_map(|value| value.parse::<f32>().ok())
        .collect()
}

fn sample_usage(ctx: &Context) -> Option<f32> {
    if ctx.cpu_sample_ms == 0 {
        return None;
    }
    let first = cpu_totals(ctx)?;
    std::thread::sleep(Duration::from_millis(ctx.cpu_sample_ms.min(2_000)));
    let second = cpu_totals(ctx)?;
    let total_delta = second.0.saturating_sub(first.0);
    let idle_delta = second.1.saturating_sub(first.1);
    if total_delta == 0 {
        return None;
    }
    Some(((total_delta.saturating_sub(idle_delta)) as f64 / total_delta as f64 * 100.0) as f32)
}

fn cpu_totals(ctx: &Context) -> Option<(u64, u64)> {
    let text = ctx.read("/proc/stat")?;
    let line = text.lines().find(|line| line.starts_with("cpu "))?;
    let values: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|value| value.parse::<u64>().ok())
        .collect();
    let total: u64 = values.iter().sum();
    let idle = values.get(3).copied().unwrap_or(0) + values.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

fn selected_features(flags: &str) -> Vec<String> {
    const KEEP: [&str; 26] = [
        "aes",
        "asimd",
        "avx",
        "avx2",
        "avx512f",
        "sve",
        "sve2",
        "vmx",
        "svm",
        "hypervisor",
        "sha_ni",
        "smep",
        "smap",
        "nx",
        "pku",
        "cet",
        "ibt",
        "sev",
        "sev_es",
        "sme",
        "virt",
        "pcid",
        "invpcid",
        "umip",
        "tdx",
        "sev_snp",
    ];
    let available: BTreeSet<&str> = flags.split_whitespace().collect();
    KEEP.iter()
        .filter(|flag| available.contains(*flag))
        .map(|flag| flag.to_string())
        .collect()
}

fn arm_implementer_name(value: &str) -> Option<String> {
    let code = value.strip_prefix("0x").unwrap_or(value);
    let code = u32::from_str_radix(code, 16).ok()?;
    Some(match code {
        0x41 => "ARM".to_string(),
        0x42 => "Broadcom".to_string(),
        0x43 => "Cavium".to_string(),
        0x44 => "Digital Equipment".to_string(),
        0x46 => "Fujitsu".to_string(),
        0x48 => "HiSilicon".to_string(),
        0x49 => "Infineon".to_string(),
        0x4d => "Motorola/Freescale".to_string(),
        0x4e => "NVIDIA".to_string(),
        0x50 => "APM".to_string(),
        0x51 => "Qualcomm".to_string(),
        0x53 => "Samsung".to_string(),
        0x56 => "Marvell".to_string(),
        0x61 => "Apple".to_string(),
        0x69 => "Intel".to_string(),
        0x6d => "Microsoft".to_string(),
        0xc0 => "Ampere".to_string(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cpuinfo_blocks() {
        let text = "processor\t: 0\nvendor_id\t: GenuineIntel\nmodel name\t: Example CPU\ncpu MHz\t\t: 2400.000\ncore id\t\t: 0\nphysical id\t: 0\n\nprocessor\t: 1\nvendor_id\t: GenuineIntel\nmodel name\t: Example CPU\ncpu MHz\t\t: 2500.000\ncore id\t\t: 1\nphysical id\t: 0\n";
        let blocks = parse_cpuinfo(text);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].get("model name").unwrap(), "Example CPU");
        assert_eq!(parse_mhz(blocks[1].get("cpu mhz").unwrap()), Some(2500));
    }

    #[test]
    fn parses_cache_sizes() {
        assert_eq!(parse_cache_size("32K"), Some(32 * 1024));
        assert_eq!(parse_cache_size("1M"), Some(1024 * 1024));
        assert_eq!(parse_cache_size("4096K"), Some(4096 * 1024));
        assert_eq!(parse_cache_size("12"), Some(12));
        assert_eq!(parse_cache_size("bad"), None);
    }

    #[test]
    fn filters_selected_features() {
        let features = selected_features("aes avx2 hypervisor made_up");
        assert_eq!(features, vec!["aes", "avx2", "hypervisor"]);
    }

    #[test]
    fn parses_cpu_index() {
        assert_eq!(cpu_index("cpu12"), Some(12));
        assert_eq!(cpu_index("cpufreq"), None);
        assert_eq!(cpu_index("cpu"), None);
    }
}
