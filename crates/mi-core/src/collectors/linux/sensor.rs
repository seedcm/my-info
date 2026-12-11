//! Temperatures, fans, voltages and power readings from hwmon and thermal.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{Report, SensorInfo};
use crate::sections::Sections;
use crate::util;

use super::Collector;

pub struct SensorCollector;

impl Collector for SensorCollector {
    fn id(&self) -> &'static str {
        "linux.sensor"
    }

    fn sections(&self) -> Sections {
        Sections::SENSOR
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.sensors = (*sensors(ctx)).clone();
        Ok(())
    }
}

/// Cached sensor inventory.
pub fn sensors(ctx: &Context) -> Arc<Vec<SensorInfo>> {
    ctx.cached("linux.sensors", || read_sensors(ctx))
}

fn read_sensors(ctx: &Context) -> Vec<SensorInfo> {
    let mut sensors = Vec::new();
    for path in util::list_dir(ctx.path("/sys/class/hwmon")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let base = format!("/sys/class/hwmon/{name}");
        let chip = ctx.read(&format!("{base}/name"));
        read_hwmon(ctx, &base, chip.as_deref(), &mut sensors);
    }
    read_thermal(ctx, &mut sensors);
    sensors.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| {
                left.chip
                    .as_deref()
                    .unwrap_or("")
                    .cmp(right.chip.as_deref().unwrap_or(""))
            })
            .then_with(|| left.name.cmp(&right.name))
    });
    sensors.dedup_by(|left, right| {
        left.kind == right.kind
            && left.name == right.name
            && left.chip == right.chip
            && (left.value - right.value).abs() < f64::EPSILON
    });
    sensors
}

fn read_hwmon(ctx: &Context, base: &str, chip: Option<&str>, sensors: &mut Vec<SensorInfo>) {
    let Ok(entries) = std::fs::read_dir(ctx.path(base)) else {
        return;
    };
    let mut names = BTreeSet::new();
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            names.insert(name.to_string());
        }
    }
    for name in names {
        let Some((prefix, index)) = split_sensor_file(&name) else {
            continue;
        };
        if !name.ends_with("_input") {
            continue;
        }
        let Some(raw) = ctx.read_f64(&format!("{base}/{name}")) else {
            continue;
        };
        let label = ctx.read(&format!("{base}/{prefix}{index}_label"));
        let label = label.unwrap_or_else(|| format!("{prefix}{index}"));
        let (kind, value, unit) = match prefix {
            "temp" => ("temperature", raw / 1000.0, "°C"),
            "fan" => ("fan", raw, "RPM"),
            "in" => ("voltage", raw / 1000.0, "V"),
            "power" => ("power", raw / 1_000_000.0, "W"),
            "curr" => ("current", raw / 1000.0, "A"),
            "energy" => ("energy", raw / 1_000_000.0, "J"),
            _ => continue,
        };
        if !value.is_finite() {
            continue;
        }
        if kind == "temperature" && !(-40.0..=200.0).contains(&value) {
            continue;
        }
        let scale = match prefix {
            "temp" => 1000.0,
            "in" => 1000.0,
            "power" => 1_000_000.0,
            "curr" => 1000.0,
            "energy" => 1_000_000.0,
            _ => 1.0,
        };
        let plausible = |value: f64| kind != "temperature" || (-40.0..=200.0).contains(&value);
        sensors.push(SensorInfo {
            kind: kind.to_string(),
            name: label,
            chip: chip.map(str::to_string),
            value,
            unit: unit.to_string(),
            min: read_scaled(ctx, base, &format!("{prefix}{index}_min"), scale)
                .filter(|value| plausible(*value)),
            max: read_scaled(ctx, base, &format!("{prefix}{index}_max"), scale)
                .filter(|value| plausible(*value)),
            crit: read_scaled(ctx, base, &format!("{prefix}{index}_crit"), scale)
                .filter(|value| plausible(*value)),
            source: Some("hwmon".to_string()),
        });
    }
}

fn split_sensor_file(name: &str) -> Option<(&str, &str)> {
    let position = name.find(|ch: char| ch.is_ascii_digit())?;
    let (prefix, rest) = name.split_at(position);
    let index = rest.split('_').next()?;
    if prefix.is_empty() || index.is_empty() || !index.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    Some((prefix, index))
}

fn read_scaled(ctx: &Context, base: &str, file: &str, scale: f64) -> Option<f64> {
    ctx.read_f64(&format!("{base}/{file}"))
        .map(|value| value / scale)
}

fn read_thermal(ctx: &Context, sensors: &mut Vec<SensorInfo>) {
    for path in util::list_dir(ctx.path("/sys/class/thermal")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.starts_with("thermal_zone") {
            continue;
        }
        let base = format!("/sys/class/thermal/{name}");
        let Some(value) = ctx.read_f64(&format!("{base}/temp")) else {
            continue;
        };
        let celsius = value / 1000.0;
        if !(-40.0..=200.0).contains(&celsius) || celsius <= 0.0 {
            continue;
        }
        let zone_type = ctx
            .read(&format!("{base}/type"))
            .unwrap_or_else(|| name.to_string());
        sensors.push(SensorInfo {
            kind: "temperature".to_string(),
            name: zone_type,
            chip: Some("thermal".to_string()),
            value: celsius,
            unit: "°C".to_string(),
            min: None,
            max: None,
            crit: None,
            source: Some("thermal".to_string()),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sensor_names() {
        assert_eq!(split_sensor_file("temp1_input"), Some(("temp", "1")));
        assert_eq!(split_sensor_file("fan2_label"), Some(("fan", "2")));
        assert_eq!(split_sensor_file("in0_input"), Some(("in", "0")));
        assert_eq!(split_sensor_file("name"), None);
    }
}
