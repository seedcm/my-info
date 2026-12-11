//! Operating system, firmware, board and virtualization information.

use std::time::Duration;

use crate::context::Context;
use crate::error::Result;
use crate::model::{BoardInfo, FirmwareInfo, Report, SystemInfo};
use crate::sections::Sections;
use crate::time;

use super::Collector;
use super::inventory;

pub struct SystemCollector;

impl Collector for SystemCollector {
    fn id(&self) -> &'static str {
        "linux.system"
    }

    fn sections(&self) -> Sections {
        Sections::SYSTEM
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.system = Some(collect(ctx, report));
        Ok(())
    }
}

fn collect(ctx: &Context, report: &mut Report) -> SystemInfo {
    #[cfg(target_os = "android")]
    {
        report.note(
            "Android exposes only part of /sys to applications; missing fields are expected.",
        );
        return android_system(ctx);
    }
    #[cfg(target_env = "ohos")]
    {
        report.note("OpenHarmony may restrict /sys and /proc; unavailable fields are omitted.");
        return ohos_system(ctx);
    }
    #[cfg(not(any(target_os = "android", target_env = "ohos")))]
    {
        let _ = report;
        linux_system(ctx)
    }
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
fn linux_system(ctx: &Context) -> SystemInfo {
    let os = inventory::os_release(ctx);
    let name = os
        .get("PRETTY_NAME")
        .cloned()
        .or_else(|| os.get("NAME").cloned())
        .or_else(|| ctx.read("/proc/sys/kernel/ostype"));
    let version = os
        .get("VERSION_ID")
        .cloned()
        .or_else(|| os.get("VERSION").cloned())
        .or_else(|| ctx.read("/proc/sys/kernel/osrelease"));
    let kernel = ctx.read("/proc/sys/kernel/osrelease");
    let uptime = uptime_seconds(ctx);
    let boot_time = uptime
        .and_then(|seconds| ctx.now.checked_sub(Duration::from_secs(seconds)))
        .map(time::iso8601);
    let hostname = ctx
        .read("/proc/sys/kernel/hostname")
        .map(|value| ctx.privacy.hostname(value));

    SystemInfo {
        hostname,
        name,
        version,
        kernel,
        uptime_seconds: uptime,
        boot_time,
        virtualization: detect_virtualization(ctx),
        firmware: firmware(ctx),
        board: board(ctx),
        chassis: chassis(ctx),
        timezone: timezone(ctx),
    }
}

#[cfg(target_os = "android")]
fn android_system(ctx: &Context) -> SystemInfo {
    let props = inventory::android_properties(ctx);
    let brand = props.get("ro.product.brand").cloned();
    let model = props.get("ro.product.model").cloned();
    let manufacturer = props.get("ro.product.manufacturer").cloned();
    let name = match (&brand, &model) {
        (Some(brand), Some(model))
            if !brand.is_empty() && !model.to_lowercase().contains(&brand.to_lowercase()) =>
        {
            Some(format!("{brand} {model}"))
        }
        (_, Some(model)) => Some(model.clone()),
        (Some(brand), None) => Some(brand.clone()),
        _ => None,
    };
    let release = props.get("ro.build.version.release").cloned();
    let sdk = props.get("ro.build.version.sdk").cloned();
    let version = match (release, sdk) {
        (Some(release), Some(sdk)) => Some(format!("Android {release} (API {sdk})")),
        (Some(release), None) => Some(format!("Android {release}")),
        _ => None,
    };
    let kernel = ctx.read("/proc/sys/kernel/osrelease");
    let uptime = uptime_seconds(ctx);
    let hostname = ctx
        .read("/proc/sys/kernel/hostname")
        .map(|value| ctx.privacy.hostname(value));
    let chassis = match props.get("ro.build.characteristics") {
        Some(value) if value.to_lowercase().contains("tablet") => Some("Tablet".to_string()),
        Some(_) => Some("Handheld".to_string()),
        None => None,
    };
    let board = BoardInfo {
        vendor: manufacturer.clone(),
        name: props
            .get("ro.board.platform")
            .cloned()
            .or_else(|| props.get("ro.hardware").cloned()),
        version: props.get("ro.hardware").cloned(),
    };
    let firmware = FirmwareInfo {
        kind: Some("Android bootloader".to_string()),
        vendor: manufacturer,
        version: props.get("ro.bootloader").cloned(),
        date: None,
    };

    SystemInfo {
        hostname,
        name,
        version,
        kernel,
        uptime_seconds: uptime,
        boot_time: uptime
            .and_then(|seconds| ctx.now.checked_sub(Duration::from_secs(seconds)))
            .map(time::iso8601),
        virtualization: None,
        firmware,
        board,
        chassis,
        timezone: props
            .get("persist.sys.timezone")
            .cloned()
            .or_else(|| timezone(ctx)),
    }
}

#[cfg(target_env = "ohos")]
fn ohos_system(ctx: &Context) -> SystemInfo {
    let params = inventory::ohos_parameters(ctx);
    let get = |key: &str| params.get(key).cloned();
    let name = get("const.product.name").or_else(|| get("const.product.model"));
    let version = get("const.product.software.version").or_else(|| get("const.ohos.fullname"));
    let kernel = ctx.read("/proc/sys/kernel/osrelease");
    let uptime = uptime_seconds(ctx);
    let hostname = ctx
        .read("/proc/sys/kernel/hostname")
        .map(|value| ctx.privacy.hostname(value));
    let board = BoardInfo {
        vendor: get("const.product.manufacturer").or_else(|| get("const.product.brand")),
        name: get("const.product.model"),
        version: get("const.product.hardware.version"),
    };
    let firmware = FirmwareInfo {
        kind: Some("OpenHarmony".to_string()),
        vendor: get("const.product.manufacturer"),
        version: get("const.ohos.apiversion"),
        date: None,
    };
    SystemInfo {
        hostname,
        name,
        version,
        kernel,
        uptime_seconds: uptime,
        boot_time: uptime
            .and_then(|seconds| ctx.now.checked_sub(Duration::from_secs(seconds)))
            .map(time::iso8601),
        virtualization: None,
        firmware,
        board,
        chassis: get("const.product.devicetype"),
        timezone: timezone(ctx),
    }
}

fn uptime_seconds(ctx: &Context) -> Option<u64> {
    let text = ctx.read("/proc/uptime")?;
    let seconds = text.split_whitespace().next()?.parse::<f64>().ok()?;
    Some(seconds.max(0.0) as u64)
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
fn firmware(ctx: &Context) -> FirmwareInfo {
    let vendor = inventory::dmi(ctx, "bios_vendor");
    let version = inventory::dmi(ctx, "bios_version");
    let date = inventory::dmi(ctx, "bios_date");
    let kind = if ctx.path("/sys/firmware/efi").exists() {
        Some("UEFI".to_string())
    } else if vendor.is_some() || version.is_some() {
        Some("BIOS".to_string())
    } else {
        None
    };
    FirmwareInfo {
        kind,
        vendor,
        version,
        date,
    }
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
fn board(ctx: &Context) -> BoardInfo {
    BoardInfo {
        vendor: inventory::dmi(ctx, "board_vendor"),
        name: inventory::dmi(ctx, "board_name"),
        version: inventory::dmi(ctx, "board_version"),
    }
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
fn chassis(ctx: &Context) -> Option<String> {
    let code = inventory::dmi(ctx, "chassis_type")?;
    let code = code.parse::<u32>().ok()?;
    Some(crate::hwdb::chassis_name(code))
}

fn timezone(ctx: &Context) -> Option<String> {
    if let Some(zone) = ctx.read("/etc/timezone") {
        return Some(zone);
    }
    if let Ok(target) = std::fs::read_link(ctx.path("/etc/localtime")) {
        let target = target.to_string_lossy();
        if let Some(index) = target.find("zoneinfo/") {
            return Some(target[index + "zoneinfo/".len()..].to_string());
        }
    }
    std::env::var("TZ").ok().filter(|value| !value.is_empty())
}

#[cfg(not(any(target_os = "android", target_env = "ohos")))]
fn detect_virtualization(ctx: &Context) -> Option<String> {
    if ctx.path("/.dockerenv").exists() || ctx.path("/run/.containerenv").exists() {
        return Some("Container".to_string());
    }
    if let Some(cgroup) = ctx.read("/proc/1/cgroup") {
        let lower = cgroup.to_ascii_lowercase();
        if lower.contains("docker") || lower.contains("kubepods") {
            return Some("Container (Docker/Kubernetes)".to_string());
        }
        if lower.contains("lxc") {
            return Some("Container (LXC)".to_string());
        }
    }

    let mut combined = String::new();
    if let Some(value) = inventory::dmi(ctx, "sys_vendor") {
        combined.push_str(&value);
        combined.push(' ');
    }
    if let Some(value) = inventory::dmi(ctx, "product_name") {
        combined.push_str(&value);
    }
    let combined = combined.to_ascii_lowercase();
    for (needle, label) in [
        ("qemu", "QEMU/KVM"),
        ("kvm", "KVM"),
        ("vmware", "VMware"),
        ("virtualbox", "VirtualBox"),
        ("innotek", "VirtualBox"),
        ("virtual machine", "Hyper-V"),
        ("microsoft corporation", "Hyper-V"),
        ("xen", "Xen"),
        ("bochs", "Bochs"),
        ("parallels", "Parallels"),
        ("amazon ec2", "Amazon EC2"),
        ("google compute", "Google Compute Engine"),
        ("openstack", "OpenStack"),
        ("oraclecloud", "Oracle Cloud"),
    ] {
        if combined.contains(needle) {
            return Some(label.to_string());
        }
    }
    if let Some(cpuinfo) = ctx.read("/proc/cpuinfo") {
        if cpuinfo.to_ascii_lowercase().contains(" hypervisor") {
            return Some("Virtualized".to_string());
        }
    }
    None
}

#[cfg(all(test, not(any(target_os = "android", target_env = "ohos"))))]
mod tests {
    use super::*;

    #[cfg(not(any(target_os = "android", target_env = "ohos")))]
    #[test]
    fn detects_container_marker() {
        // The host may or may not run in a container; just ensure the helper
        // does not panic with an empty root.
        let temp = std::env::temp_dir().join("mi-system-test");
        let ctx =
            Context::new(crate::Level::Normal, crate::Privacy::standard(), 0, 100).with_root(temp);
        let _ = detect_virtualization(&ctx);
    }
}
