//! Detect missing drivers, unrecognised devices, thermal, storage, battery and
//! kernel problems.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::context::Context;
use crate::model::{Problem, severity};
use crate::sections::Sections;

use super::Collector;
use super::inventory;
use super::{battery, sensor, storage};

pub struct ProblemCollector;

impl Collector for ProblemCollector {
    fn id(&self) -> &'static str {
        "linux.problem"
    }

    fn sections(&self) -> Sections {
        Sections::PROBLEM
    }

    fn collect(&self, ctx: &Context, report: &mut crate::model::Report) -> crate::Result<()> {
        report.problems = (*problems(ctx)).clone();
        Ok(())
    }
}

/// Cached problem inventory.
pub fn problems(ctx: &Context) -> Arc<Vec<Problem>> {
    ctx.cached("linux.problems", || build_problems(ctx))
}

fn build_problems(ctx: &Context) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push = |problem: Problem| {
        let key = format!(
            "{}|{}|{}",
            problem.code,
            problem.device.as_deref().unwrap_or(""),
            problem.title
        );
        if seen.insert(key) {
            problems.push(problem);
        }
    };

    check_pci(ctx, &mut push);
    check_usb(ctx, &mut push);
    check_sensors(ctx, &mut push);
    check_batteries(ctx, &mut push);
    check_disks(ctx, &mut push);
    check_networks(ctx, &mut push);
    check_kernel(ctx, &mut push);

    problems
}

fn check_pci(ctx: &Context, push: &mut impl FnMut(Problem)) {
    for pci in inventory::pci_devices(ctx).iter() {
        let device = format!("pci:{}", pci.address);
        let name = pci.name().unwrap_or_else(|| "PCI device".to_string());
        if pci.driver.is_none() {
            let severity = if pci.class == 0x06 {
                severity::INFO
            } else {
                severity::WARNING
            };
            push(
                Problem::new(
                    "pci.no_driver",
                    severity,
                    format!("{} has no driver bound", name),
                )
                .detail(format!(
                    "{} at {} ({}), driver not bound",
                    pci.class_name,
                    pci.address,
                    pci.hardware_id()
                ))
                .device(device.clone())
                .source("pci"),
            );
        }
        if pci.runtime_status.as_deref() == Some("error") {
            push(
                Problem::new(
                    "pci.runtime_error",
                    severity::WARNING,
                    format!("{} reports a runtime error", name),
                )
                .detail(format!(
                    "{} at {} has power/runtime_status=error",
                    pci.class_name, pci.address
                ))
                .device(device.clone())
                .source("pci"),
            );
        }
        if pci.enable == Some(false) {
            push(
                Problem::new(
                    "pci.disabled",
                    severity::INFO,
                    format!("{} is disabled", name),
                )
                .detail(format!(
                    "{} at {} is disabled in sysfs",
                    pci.class_name, pci.address
                ))
                .device(device.clone())
                .source("pci"),
            );
        }
        if pci.aer_errors > 0 {
            push(
                Problem::new(
                    "pci.aer_errors",
                    severity::WARNING,
                    format!("{} reports PCIe errors", name),
                )
                .detail(format!(
                    "{} AER error counters are non-zero at {}",
                    pci.aer_errors, pci.address
                ))
                .device(device.clone())
                .source("pci"),
            );
        }
        if pci.identified == Some(false) && pci.driver.is_some() {
            push(
                Problem::new(
                    "pci.unrecognised",
                    severity::INFO,
                    format!("Unrecognised PCI device {}", pci.hardware_id()),
                )
                .detail(format!(
                    "{} at {} is not present in the installed pci.ids database",
                    pci.class_name, pci.address
                ))
                .device(device.clone())
                .source("pci"),
            );
        }
        if let (Some(current), Some(maximum)) = (
            speed_value(pci.current_link_speed.as_deref()),
            speed_value(pci.max_link_speed.as_deref()),
        ) {
            if maximum > 0.0 && current + 0.01 < maximum {
                push(
                    Problem::new(
                        "pci.link_downgraded",
                        severity::INFO,
                        format!("{} is using a reduced PCIe link", name),
                    )
                    .detail(format!(
                        "current {} vs maximum {} at {} (power saving or a slot limitation)",
                        current, maximum, pci.address
                    ))
                    .device(device.clone())
                    .source("pci"),
                );
            }
        }
    }
}

fn speed_value(value: Option<&str>) -> Option<f64> {
    value?.split_whitespace().next()?.parse().ok()
}

fn check_usb(ctx: &Context, push: &mut impl FnMut(Problem)) {
    for usb in inventory::usb_devices(ctx).iter() {
        let device = format!("usb:{}", usb.path);
        if usb.status() == crate::model::device_status::UNBOUND {
            let unbound = usb
                .interfaces
                .iter()
                .filter(|interface| interface.driver.is_none())
                .count();
            let detail = if usb.interfaces.is_empty() {
                "no driver is bound to the USB device".to_string()
            } else {
                format!(
                    "{unbound} of {} interfaces have no driver",
                    usb.interfaces.len()
                )
            };
            push(
                Problem::new(
                    "usb.no_driver",
                    severity::INFO,
                    format!("USB device {} has unbound interfaces", usb.hardware_id()),
                )
                .detail(detail)
                .device(device.clone())
                .source("usb"),
            );
        }
        if usb.identified == Some(false) {
            push(
                Problem::new(
                    "usb.unrecognised",
                    severity::INFO,
                    format!("Unrecognised USB device {}", usb.hardware_id()),
                )
                .detail(format!(
                    "{} is not present in the installed usb.ids database",
                    usb.name()
                ))
                .device(device.clone())
                .source("usb"),
            );
        }
    }
}

fn check_sensors(ctx: &Context, push: &mut impl FnMut(Problem)) {
    for sensor in sensor::sensors(ctx).iter() {
        if sensor.kind != "temperature" {
            continue;
        }
        let label = sensor
            .chip
            .as_deref()
            .map(|chip| format!("{chip}/{}", sensor.name))
            .unwrap_or_else(|| sensor.name.clone());
        if let Some(crit) = sensor.crit {
            if sensor.value >= crit {
                push(
                    Problem::new(
                        "thermal.critical",
                        severity::CRITICAL,
                        format!("{} is at or above its critical temperature", label),
                    )
                    .detail(format!("{:.1} °C (critical {:.1} °C)", sensor.value, crit))
                    .source("thermal"),
                );
                continue;
            }
        }
        if sensor.value >= 95.0 {
            push(
                Problem::new(
                    "thermal.high",
                    severity::WARNING,
                    format!("{} is running hot", label),
                )
                .detail(format!("{:.1} °C", sensor.value))
                .source("thermal"),
            );
        } else if sensor.value >= 90.0 {
            push(
                Problem::new("thermal.warm", severity::INFO, format!("{} is warm", label))
                    .detail(format!("{:.1} °C", sensor.value))
                    .source("thermal"),
            );
        }
    }
}

fn check_batteries(ctx: &Context, push: &mut impl FnMut(Problem)) {
    let battery = battery::battery_report(ctx);
    for device in &battery.devices {
        if let Some(capacity) = device.capacity_percent {
            if capacity < 10.0 && device.status.as_deref() == Some("Discharging") {
                push(
                    Problem::new(
                        "battery.low",
                        severity::WARNING,
                        format!("Battery {} is low", device.name),
                    )
                    .detail(format!("{capacity:.1}% remaining while discharging"))
                    .source("battery"),
                );
            }
        }
        if let Some(health) = device.health_percent {
            if health < 60.0 {
                push(
                    Problem::new(
                        "battery.degraded",
                        severity::WARNING,
                        format!("Battery {} has degraded capacity", device.name),
                    )
                    .detail(format!("{health:.1}% of design capacity remains"))
                    .source("battery"),
                );
            }
        }
    }
}

fn check_disks(ctx: &Context, push: &mut impl FnMut(Problem)) {
    for disk in storage::disks(ctx).iter() {
        for mount in &disk.mountpoints {
            let Some(percent) = mount.percent_used else {
                continue;
            };
            if percent >= 99.0 {
                push(
                    Problem::new(
                        "disk.full",
                        severity::CRITICAL,
                        format!("Filesystem {} is almost full", mount.mount_point),
                    )
                    .detail(format!("{:.0}% used on {}", percent, disk.name))
                    .source("disk"),
                );
            } else if percent >= 95.0 {
                push(
                    Problem::new(
                        "disk.low_space",
                        severity::WARNING,
                        format!("Filesystem {} has little free space", mount.mount_point),
                    )
                    .detail(format!("{:.0}% used on {}", percent, disk.name))
                    .source("disk"),
                );
            }
        }
    }
}

fn check_networks(ctx: &Context, push: &mut impl FnMut(Problem)) {
    for network in super::network::networks(ctx).iter() {
        let errors = network.rx_errors.saturating_add(network.tx_errors);
        if errors > 0 {
            push(
                Problem::new(
                    "network.errors",
                    severity::INFO,
                    format!("Network interface {} reports errors", network.name),
                )
                .detail(format!(
                    "{} receive errors, {} transmit errors",
                    network.rx_errors, network.tx_errors
                ))
                .source("network"),
            );
        }
    }
}

fn check_kernel(ctx: &Context, push: &mut impl FnMut(Problem)) {
    let Some(tainted) = ctx.read_u64("/proc/sys/kernel/tainted") else {
        return;
    };
    if tainted == 0 {
        return;
    }
    push(
        Problem::new(
            "kernel.tainted",
            severity::INFO,
            "Kernel is tainted".to_string(),
        )
        .detail(format!(
            "taint flags 0x{tainted:x}: {}",
            taint_labels(tainted)
        ))
        .source("kernel"),
    );
}

fn taint_labels(tainted: u64) -> String {
    const LABELS: [(u64, &str); 12] = [
        (1 << 0, "proprietary module"),
        (1 << 1, "forced module load"),
        (1 << 2, "unsupported kernel"),
        (1 << 3, "forced module load"),
        (1 << 4, "machine check"),
        (1 << 5, "bad page"),
        (1 << 6, "user requested"),
        (1 << 7, "kernel died"),
        (1 << 8, "ACPI table overridden"),
        (1 << 10, "live patched"),
        (1 << 12, "staging driver"),
        (1 << 13, "firmware workaround"),
    ];
    let mut labels = Vec::new();
    for (bit, label) in LABELS {
        if tainted & bit != 0 {
            labels.push(label);
        }
    }
    if labels.is_empty() {
        "unknown flags".to_string()
    } else {
        labels.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_taint_bits() {
        assert_eq!(taint_labels(1), "proprietary module");
        assert_eq!(
            taint_labels(1 | 1 << 12),
            "proprietary module, staging driver"
        );
        assert_eq!(taint_labels(0), "unknown flags");
    }

    #[test]
    fn parses_speed_values() {
        assert_eq!(speed_value(Some("8.0 GT/s PCIe")), Some(8.0));
        assert_eq!(speed_value(Some("unknown")), None);
    }
}
