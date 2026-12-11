//! Loaded kernel modules and bound drivers.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{DriverInfo, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;

pub struct DriverCollector;

impl Collector for DriverCollector {
    fn id(&self) -> &'static str {
        "linux.driver"
    }

    fn sections(&self) -> Sections {
        Sections::DRIVER
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.drivers = (*drivers(ctx)).clone();
        Ok(())
    }
}

/// Cached driver inventory.
pub fn drivers(ctx: &Context) -> Arc<Vec<DriverInfo>> {
    ctx.cached("linux.drivers", || read_drivers(ctx))
}

fn read_drivers(ctx: &Context) -> Vec<DriverInfo> {
    let modules = modules(ctx);
    let counts = bound_counts(ctx);
    let mut drivers = Vec::new();
    let mut seen = BTreeMap::new();

    for (name, devices) in &counts {
        let version = modules
            .get(name)
            .cloned()
            .flatten()
            .or_else(|| super::inventory::driver_version(ctx, name));
        seen.insert(name.clone(), (version, *devices));
    }

    if counts.is_empty() {
        for (name, version) in &modules {
            seen.insert(name.clone(), (version.clone(), 0));
        }
    }

    for (name, version) in &modules {
        seen.entry(name.clone()).or_insert((version.clone(), 0));
    }

    for (name, (version, devices)) in seen {
        let is_module = modules.contains_key(&name);
        drivers.push(DriverInfo {
            name,
            kind: if is_module { "module" } else { "builtin" }.to_string(),
            version,
            vendor: None,
            devices,
            loaded: is_module || devices > 0,
        });
    }
    drivers
}

fn modules(ctx: &Context) -> BTreeMap<String, Option<String>> {
    let mut modules = BTreeMap::new();
    let Some(text) = ctx.read("/proc/modules") else {
        return modules;
    };
    for line in text.lines() {
        let Some(name) = line.split_whitespace().next() else {
            continue;
        };
        let version = super::inventory::driver_version(ctx, name);
        modules.insert(name.to_string(), version);
    }
    modules
}

fn bound_counts(ctx: &Context) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for bus in ["pci", "usb", "platform", "acpi", "scsi"] {
        let base = format!("/sys/bus/{bus}/drivers");
        for path in util::list_dir(ctx.path(&base)) {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let mut devices = 0;
            if let Ok(entries) = std::fs::read_dir(ctx.path(&format!("{base}/{name}"))) {
                for entry in entries.flatten() {
                    let Some(file_name) = entry.file_name().to_str().map(str::to_string) else {
                        continue;
                    };
                    if matches!(
                        file_name.as_str(),
                        "module" | "bind" | "unbind" | "uevent" | "new_id" | "remove_id"
                    ) {
                        continue;
                    }
                    if entry
                        .file_type()
                        .map(|kind| kind.is_symlink())
                        .unwrap_or(false)
                    {
                        devices += 1;
                    }
                }
            }
            if devices > 0 {
                *counts.entry(name.to_string()).or_insert(0) += devices;
            }
        }
    }
    counts
}
