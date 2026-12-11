//! AC state and battery information from `/sys/class/power_supply`.

use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{BatteryInfo, BatteryReport, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;

pub struct BatteryCollector;

impl Collector for BatteryCollector {
    fn id(&self) -> &'static str {
        "linux.battery"
    }

    fn sections(&self) -> Sections {
        Sections::BATTERY
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        let battery = battery_report(ctx);
        let battery = if battery.devices.is_empty() && battery.ac_online.is_none() {
            None
        } else {
            Some((*battery).clone())
        };
        report.battery = battery;
        Ok(())
    }
}

/// Cached AC and battery state.
pub fn battery_report(ctx: &Context) -> Arc<BatteryReport> {
    ctx.cached("linux.battery", || read_battery(ctx))
}

fn read_battery(ctx: &Context) -> BatteryReport {
    let mut report = BatteryReport::default();
    for path in util::list_dir(ctx.path("/sys/class/power_supply")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let base = format!("/sys/class/power_supply/{name}");
        let supply_type = ctx.read(&format!("{base}/type")).unwrap_or_default();
        match supply_type.as_str() {
            "Mains" | "AC" | "USB_PD" | "USB" => {
                if let Some(online) = ctx.read_u64(&format!("{base}/online")) {
                    if online != 0 {
                        report.ac_online = Some(true);
                    } else if report.ac_online.is_none() {
                        report.ac_online = Some(false);
                    }
                }
            }
            "Battery" => {
                if let Some(battery) = read_battery_device(ctx, name, &base) {
                    report.devices.push(battery);
                }
            }
            _ => {}
        }
    }
    report
        .devices
        .sort_by(|left, right| left.name.cmp(&right.name));
    report
}

fn read_battery_device(ctx: &Context, name: &str, base: &str) -> Option<BatteryInfo> {
    let status = ctx.read(&format!("{base}/status"));
    let voltage = ctx
        .read_u64(&format!("{base}/voltage_now"))
        .map(|value| value as f64 / 1_000_000.0);
    let charge_now = ctx
        .read_u64(&format!("{base}/charge_now"))
        .map(|value| value as f64);
    let charge_full = ctx
        .read_u64(&format!("{base}/charge_full"))
        .map(|value| value as f64);
    let charge_design = ctx
        .read_u64(&format!("{base}/charge_full_design"))
        .map(|value| value as f64);
    let energy_now = ctx
        .read_u64(&format!("{base}/energy_now"))
        .map(|value| value as f64 / 1_000_000.0);
    let energy_full = ctx
        .read_u64(&format!("{base}/energy_full"))
        .map(|value| value as f64 / 1_000_000.0);
    let energy_design = ctx
        .read_u64(&format!("{base}/energy_full_design"))
        .map(|value| value as f64 / 1_000_000.0);

    let energy_now = energy_now.or_else(|| match (charge_now, voltage) {
        (Some(charge), Some(voltage)) => Some(charge * voltage / 1_000_000.0),
        _ => None,
    });
    let energy_full = energy_full.or_else(|| match (charge_full, voltage) {
        (Some(charge), Some(voltage)) => Some(charge * voltage / 1_000_000.0),
        _ => None,
    });
    let energy_design = energy_design.or_else(|| match (charge_design, voltage) {
        (Some(charge), Some(voltage)) => Some(charge * voltage / 1_000_000.0),
        _ => None,
    });

    let power_w = ctx
        .read_u64(&format!("{base}/power_now"))
        .map(|value| value as f64 / 1_000_000.0)
        .or_else(|| {
            let current = ctx.read_u64(&format!("{base}/current_now"))? as f64 / 1_000_000.0;
            voltage.map(|voltage| current * voltage)
        });
    let capacity_percent = ctx
        .read_u64(&format!("{base}/capacity"))
        .map(|value| value as f64)
        .or_else(|| match (energy_now, energy_full) {
            (Some(now), Some(full)) if full > 0.0 => Some(now / full * 100.0),
            _ => None,
        });
    let health_percent = match (energy_full, energy_design) {
        (Some(full), Some(design)) if design > 0.0 => Some(full / design * 100.0),
        _ => match (charge_full, charge_design) {
            (Some(full), Some(design)) if design > 0.0 => Some(full / design * 100.0),
            _ => None,
        },
    };
    let time_remaining_seconds = match (status.as_deref(), power_w, energy_now, energy_full) {
        (Some("Discharging"), Some(power), Some(now), _) if power > 0.01 => {
            Some((now / power * 3600.0).max(0.0) as u64)
        }
        (Some("Charging"), Some(power), Some(now), Some(full)) if power > 0.01 && full > now => {
            Some(((full - now) / power * 3600.0).max(0.0) as u64)
        }
        _ => None,
    };

    Some(BatteryInfo {
        name: name.to_string(),
        status,
        capacity_percent: capacity_percent.map(|value| value.clamp(0.0, 100.0)),
        health_percent: health_percent.map(|value| value.clamp(0.0, 200.0)),
        energy_now_wh: energy_now,
        energy_full_wh: energy_full,
        power_w,
        voltage_v: voltage,
        cycle_count: ctx.read_u64(&format!("{base}/cycle_count")),
        time_remaining_seconds,
        technology: ctx.read(&format!("{base}/technology")),
        model: ctx.read(&format!("{base}/model_name")),
        manufacturer: ctx.read(&format!("{base}/manufacturer")),
        serial: ctx
            .read(&format!("{base}/serial_number"))
            .map(|value| ctx.privacy.serial(value)),
    })
}
