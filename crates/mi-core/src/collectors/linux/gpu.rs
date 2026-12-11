//! Graphics adapters from PCI/DRM, with NVIDIA and Android extras.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{GpuInfo, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;
use super::inventory;

pub struct GpuCollector;

impl Collector for GpuCollector {
    fn id(&self) -> &'static str {
        "linux.gpu"
    }

    fn sections(&self) -> Sections {
        Sections::GPU
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.gpus = (*gpus(ctx)).clone();
        Ok(())
    }
}

/// Cached graphics adapter inventory.
pub fn gpus(ctx: &Context) -> Arc<Vec<GpuInfo>> {
    ctx.cached("linux.gpus", || build_gpus(ctx))
}

fn build_gpus(ctx: &Context) -> Vec<GpuInfo> {
    let mut gpus = Vec::new();
    let mut seen = BTreeSet::new();

    for pci in inventory::pci_devices(ctx).iter() {
        if pci.class != 0x03 {
            continue;
        }
        let base = format!("/sys/bus/pci/devices/{}", pci.address);
        let id = format!("pci:{}", pci.address);
        if !seen.insert(id.clone()) {
            continue;
        }
        gpus.push(GpuInfo {
            id: Some(id),
            vendor: pci.vendor_name.clone(),
            vendor_id: Some(format!("{:04x}", pci.vendor_id)),
            device_id: Some(format!("{:04x}", pci.device_id)),
            model: pci.name(),
            driver: pci.driver.clone(),
            driver_version: pci.driver_version.clone(),
            memory_total_bytes: ctx.read_u64(&format!("{base}/mem_info_vram_total")),
            memory_used_bytes: ctx.read_u64(&format!("{base}/mem_info_vram_used")),
            temperature_c: hwmon_temperature(ctx, &base),
            utilization_percent: ctx
                .read_f64(&format!("{base}/gpu_busy_percent"))
                .map(|value| value.clamp(0.0, 100.0)),
            resolution: resolution_for(ctx, &pci.address),
            status: Some(pci.status().to_string()),
            identified: pci.identified,
        });
    }

    augment_nvidia(ctx, &mut gpus);
    append_non_pci_drm(ctx, &mut gpus, &mut seen);
    #[cfg(target_os = "android")]
    append_android_gpus(ctx, &mut gpus, &mut seen);

    gpus
}

fn hwmon_temperature(ctx: &Context, base: &str) -> Option<f64> {
    for path in util::list_dir(ctx.path(&format!("{base}/hwmon"))) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if let Some(value) = ctx.read_f64(&format!("{base}/hwmon/{name}/temp1_input")) {
            let celsius = value / 1000.0;
            if (-40.0..=150.0).contains(&celsius) {
                return Some(celsius);
            }
        }
    }
    None
}

fn resolution_for(ctx: &Context, address: &str) -> Option<String> {
    for path in util::list_dir(ctx.path("/sys/class/drm")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.starts_with("card") || !name.contains('-') {
            continue;
        }
        let device = path.join("device");
        let Ok(target) = std::fs::canonicalize(&device) else {
            continue;
        };
        if !target.to_string_lossy().contains(address) {
            continue;
        }
        if ctx
            .read(&format!("/sys/class/drm/{name}/status"))
            .as_deref()
            != Some("connected")
        {
            continue;
        }
        if let Some(modes) = ctx.read(&format!("/sys/class/drm/{name}/modes")) {
            if let Some(mode) = modes.lines().next() {
                return Some(mode.to_string());
            }
        }
    }
    None
}

fn augment_nvidia(ctx: &Context, gpus: &mut [GpuInfo]) {
    let version = ctx.read("/proc/driver/nvidia/version").and_then(|text| {
        let mut tokens = text.split_whitespace();
        while let Some(token) = tokens.next() {
            if token == "Module" {
                return tokens.next().map(str::to_string);
            }
        }
        None
    });

    for path in util::list_dir(ctx.path("/proc/driver/nvidia/gpus")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(text) = ctx.read(&format!("/proc/driver/nvidia/gpus/{name}/information")) else {
            continue;
        };
        let mut model = None;
        let mut bus = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "Model" => model = Some(value.trim().to_string()),
                "Bus Location" => bus = Some(value.trim().to_string()),
                _ => {}
            }
        }
        let Some(bus) = bus else {
            continue;
        };
        let id = format!("pci:{bus}");
        if let Some(gpu) = gpus
            .iter_mut()
            .find(|gpu| gpu.id.as_deref() == Some(id.as_str()))
        {
            if let Some(model) = model {
                gpu.model = Some(model);
            }
            gpu.vendor = Some("NVIDIA".to_string());
            if gpu.driver_version.is_none() {
                gpu.driver_version = version.clone();
            }
        }
    }
}

fn append_non_pci_drm(ctx: &Context, gpus: &mut Vec<GpuInfo>, seen: &mut BTreeSet<String>) {
    for path in util::list_dir(ctx.path("/sys/class/drm")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        if ctx
            .read(&format!("/sys/class/drm/{name}/device/vendor"))
            .is_some()
        {
            // PCI adapters are already represented by the PCI inventory.
            continue;
        }
        let id = format!("drm:{name}");
        if !seen.insert(id.clone()) {
            continue;
        }
        let driver = util::symlink_basename(path.join("device/driver"));
        let model = ctx
            .read(&format!("/sys/class/drm/{name}/device/of_node/model"))
            .or_else(|| driver.clone())
            .unwrap_or_else(|| "Display controller".to_string());
        gpus.push(GpuInfo {
            id: Some(id),
            model: Some(model),
            driver,
            status: Some("ok".to_string()),
            ..GpuInfo::default()
        });
    }
}

#[cfg(target_os = "android")]
fn append_android_gpus(ctx: &Context, gpus: &mut Vec<GpuInfo>, seen: &mut BTreeSet<String>) {
    let props = inventory::android_properties(ctx);
    let egl = props
        .get("ro.hardware.egl")
        .cloned()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let platform = props.get("ro.board.platform").cloned();
    let kgsl = ctx.path("/sys/class/kgsl/kgsl-3d0");
    if kgsl.exists() && seen.insert("android:kgsl".to_string()) {
        let model = match egl.as_str() {
            value if value.contains("adreno") => Some("Qualcomm Adreno GPU".to_string()),
            _ => Some(
                platform
                    .clone()
                    .map(|value| format!("{value} GPU"))
                    .unwrap_or_else(|| "Qualcomm GPU".to_string()),
            ),
        };
        gpus.push(GpuInfo {
            id: Some("android:kgsl".to_string()),
            vendor: Some("Qualcomm".to_string()),
            model,
            driver: Some("kgsl".to_string()),
            utilization_percent: ctx
                .read_f64("/sys/class/kgsl/kgsl-3d0/gpu_busy_percentage")
                .map(|value| value.clamp(0.0, 100.0)),
            status: Some("ok".to_string()),
            ..GpuInfo::default()
        });
    }
    let mali = ctx.path("/sys/class/misc/mali0");
    if mali.exists() && seen.insert("android:mali".to_string()) {
        gpus.push(GpuInfo {
            id: Some("android:mali".to_string()),
            vendor: Some("ARM".to_string()),
            model: Some("Mali GPU".to_string()),
            driver: Some("mali".to_string()),
            status: Some("ok".to_string()),
            ..GpuInfo::default()
        });
    }
    if gpus.is_empty() && !egl.is_empty() {
        let model = platform
            .map(|value| format!("{value} ({egl})"))
            .unwrap_or(egl);
        gpus.push(GpuInfo {
            id: Some("android:property".to_string()),
            model: Some(model),
            status: Some("ok".to_string()),
            ..GpuInfo::default()
        });
    }
}
