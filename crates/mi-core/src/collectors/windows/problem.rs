//! Device, thermal, storage and battery problems on Windows.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::context::Context;
use crate::model::{Problem, severity};
use crate::util;

use super::{ps, sections};

/// Cached Windows problem inventory.
pub fn problems(ctx: &Context) -> Arc<Vec<Problem>> {
    ctx.cached("windows.problems", || build_problems(ctx))
}

fn build_problems(ctx: &Context) -> Vec<Problem> {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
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

    for entity in ps::array(data, "pnp_devices") {
        let Some(raw_id) = ps::string(entity, "DeviceID") else {
            continue;
        };
        let name = ps::string(entity, "Name").unwrap_or_else(|| "Unknown device".to_string());
        let device = format!("pnp:{}", ctx.privacy.device_id(&raw_id));
        let code = ps::u64(entity, "ConfigManagerErrorCode");
        let status = ps::string(entity, "Status");
        let unknown_name = name.to_ascii_lowercase().contains("unknown");
        match code {
            Some(28) => push(
                Problem::new(
                    "pnp.no_driver",
                    severity::WARNING,
                    format!("No driver installed for {name}"),
                )
                .detail(sections::error_code_text(28))
                .device(device.clone())
                .source("pnp"),
            ),
            Some(22) => push(
                Problem::new(
                    "pnp.disabled",
                    severity::INFO,
                    format!("Device is disabled: {name}"),
                )
                .detail(sections::error_code_text(22))
                .device(device.clone())
                .source("pnp"),
            ),
            Some(code) if code > 0 => push(
                Problem::new(
                    "pnp.error",
                    severity::WARNING,
                    format!("Device problem: {name}"),
                )
                .detail(sections::error_code_text(code))
                .device(device.clone())
                .source("pnp"),
            ),
            _ => {
                if let Some(status) = status.as_deref() {
                    if status != "OK" && status != "Unknown" {
                        push(
                            Problem::new(
                                "pnp.error",
                                severity::WARNING,
                                format!("Device reports {status}: {name}"),
                            )
                            .device(device.clone())
                            .source("pnp"),
                        );
                    }
                }
            }
        }
        if unknown_name && code != Some(28) {
            push(
                Problem::new(
                    "pnp.unknown",
                    severity::INFO,
                    format!("Unidentified device: {name}"),
                )
                .detail(format!("device path {}", ctx.privacy.device_id(&raw_id)))
                .device(device)
                .source("pnp"),
            );
        }
    }

    for zone in ps::array(data, "thermal_zones") {
        let Some(raw) = ps::u64(zone, "CurrentTemperature") else {
            continue;
        };
        let celsius = raw as f64 / 10.0 - 273.15;
        if !(-40.0..=200.0).contains(&celsius) {
            continue;
        }
        let name =
            ps::string(zone, "InstanceName").unwrap_or_else(|| "ACPI thermal zone".to_string());
        if celsius >= 100.0 {
            push(
                Problem::new(
                    "thermal.critical",
                    severity::CRITICAL,
                    format!("Thermal zone {name} is critical"),
                )
                .detail(format!("{celsius:.1} °C"))
                .source("thermal"),
            );
        } else if celsius >= 90.0 {
            push(
                Problem::new(
                    "thermal.high",
                    severity::WARNING,
                    format!("Thermal zone {name} is hot"),
                )
                .detail(format!("{celsius:.1} °C"))
                .source("thermal"),
            );
        }
    }

    for battery in ps::array(data, "batteries") {
        let Some(capacity) = ps::u64(battery, "EstimatedChargeRemaining") else {
            continue;
        };
        let charging = matches!(
            ps::u64(battery, "BatteryStatus"),
            Some(2 | 3 | 6 | 7 | 8 | 9)
        );
        if capacity < 10 && !charging {
            push(
                Problem::new(
                    "battery.low",
                    severity::WARNING,
                    "Battery is low".to_string(),
                )
                .detail(format!("{capacity}% remaining"))
                .source("battery"),
            );
        }
    }

    let mut logicals = Vec::new();
    for disk in ps::array(data, "logical_disks") {
        let Some(drive) = ps::string(disk, "DeviceID") else {
            continue;
        };
        let Some(total) = ps::u64(disk, "Size") else {
            continue;
        };
        if total == 0 {
            continue;
        }
        let free = ps::u64(disk, "FreeSpace").unwrap_or(0);
        let used = total.saturating_sub(free);
        if let Some(percent) = util::percent(used, total) {
            logicals.push((drive, percent));
        }
    }
    for (drive, percent) in logicals {
        if percent >= 99.0 {
            push(
                Problem::new(
                    "disk.full",
                    severity::CRITICAL,
                    format!("Volume {drive} is almost full"),
                )
                .detail(format!("{percent:.0}% used"))
                .source("disk"),
            );
        } else if percent >= 95.0 {
            push(
                Problem::new(
                    "disk.low_space",
                    severity::WARNING,
                    format!("Volume {drive} has little free space"),
                )
                .detail(format!("{percent:.0}% used"))
                .source("disk"),
            );
        }
    }

    for disk in ps::array(data, "physical_disks") {
        let Some(health) = ps::string(disk, "HealthStatus") else {
            continue;
        };
        if health.eq_ignore_ascii_case("Healthy") || health.eq_ignore_ascii_case("Unknown") {
            continue;
        }
        let name = ps::string(disk, "FriendlyName").unwrap_or_else(|| "Physical disk".to_string());
        let mut problem = Problem::new(
            "disk.health",
            if health.eq_ignore_ascii_case("Unhealthy") {
                severity::CRITICAL
            } else {
                severity::WARNING
            },
            format!("Disk health is {health}: {name}"),
        )
        .source("disk");
        if let Some(serial) = ps::string(disk, "SerialNumber") {
            problem = problem.detail(format!("serial {}", ctx.privacy.serial(serial)));
        }
        push(problem);
    }

    problems
}
