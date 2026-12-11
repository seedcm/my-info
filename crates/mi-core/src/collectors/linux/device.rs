//! Unified PCI, USB, platform and ACPI device inventory.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{DeviceInfo, Report, device_status};
use crate::sections::{Level, Sections};

use super::Collector;
use super::inventory::{self, PciDevice, PlatformDevice, UsbDevice};

pub struct DeviceCollector;

impl Collector for DeviceCollector {
    fn id(&self) -> &'static str {
        "linux.device"
    }

    fn sections(&self) -> Sections {
        Sections::DEVICE
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        let all = devices(ctx);
        if all.len() > ctx.device_limit {
            report.note(format!(
                "Device inventory truncated to {} entries (of {}).",
                ctx.device_limit,
                all.len()
            ));
            report.devices = all.iter().take(ctx.device_limit).cloned().collect();
        } else {
            report.devices = (*all).clone();
        }
        Ok(())
    }
}

/// Cached unified device inventory.
pub fn devices(ctx: &Context) -> Arc<Vec<DeviceInfo>> {
    ctx.cached("linux.devices", || {
        let mut devices = Vec::new();
        for pci in inventory::pci_devices(ctx).iter() {
            devices.push(from_pci(pci));
        }
        for usb in inventory::usb_devices(ctx).iter() {
            devices.push(from_usb(ctx, usb));
        }
        let detailed = ctx.level.at_least(Level::Detail);
        for platform in inventory::platform_devices(ctx).iter() {
            if keep_platform(platform, detailed) {
                devices.push(from_platform(platform));
            }
        }
        for acpi in inventory::acpi_devices(ctx).iter() {
            if keep_platform(acpi, detailed) {
                devices.push(from_platform(acpi));
            }
        }
        devices.sort_by(|left, right| {
            left.bus
                .cmp(&right.bus)
                .then_with(|| left.id.cmp(&right.id))
        });
        devices
    })
}

fn keep_platform(device: &PlatformDevice, detailed: bool) -> bool {
    if detailed {
        return true;
    }
    if device.bus == "acpi" {
        if device.driver.is_some() {
            return true;
        }
        let hid = device.hid.as_deref().unwrap_or("");
        return hid.starts_with("PNP0C")
            || matches!(hid, "ACPI0003" | "INT3400" | "PNP0A03" | "PNP0A08");
    }
    device.driver.is_some()
        && !device.name.starts_with("reg-")
        && !device.name.starts_with("platform")
        && !device.name.starts_with("pci")
}

fn from_pci(pci: &PciDevice) -> DeviceInfo {
    let mut properties = BTreeMap::new();
    if let (Some(vendor), Some(device)) = (pci.subsystem_vendor, pci.subsystem_device) {
        properties.insert(
            "subsystem".to_string(),
            format!("{vendor:04x}:{device:04x}"),
        );
    }
    if let Some(revision) = pci.revision {
        properties.insert("revision".to_string(), format!("{revision:02x}"));
    }
    properties.insert("prog_if".to_string(), format!("{:02x}", pci.prog_if));
    if let Some(value) = &pci.current_link_speed {
        properties.insert("current_link_speed".to_string(), value.clone());
    }
    if let Some(value) = pci.current_link_width {
        properties.insert("current_link_width".to_string(), value.to_string());
    }
    if let Some(value) = &pci.max_link_speed {
        properties.insert("max_link_speed".to_string(), value.clone());
    }
    if let Some(value) = pci.max_link_width {
        properties.insert("max_link_width".to_string(), value.to_string());
    }
    if let Some(value) = pci.numa_node {
        properties.insert("numa_node".to_string(), value.to_string());
    }
    if let Some(value) = pci.irq {
        properties.insert("irq".to_string(), value.to_string());
    }
    if let Some(value) = pci.enable {
        properties.insert("enabled".to_string(), value.to_string());
    }
    if pci.aer_errors > 0 {
        properties.insert("aer_errors".to_string(), pci.aer_errors.to_string());
    }

    let error = match pci.runtime_status.as_deref() {
        Some("error") => Some("device runtime status is error".to_string()),
        _ if pci.enable == Some(false) => Some("disabled by firmware".to_string()),
        _ => None,
    };
    DeviceInfo {
        id: format!("pci:{}", pci.address),
        bus: "pci".to_string(),
        address: Some(pci.address.clone()),
        name: pci.name(),
        vendor: pci.vendor_name.clone(),
        vendor_id: Some(format!("{:04x}", pci.vendor_id)),
        device_id: Some(format!("{:04x}", pci.device_id)),
        class: Some(pci.class_name.clone()),
        class_id: Some(format!("{:02x}{:02x}", pci.class, pci.subclass)),
        driver: pci.driver.clone(),
        driver_version: pci.driver_version.clone(),
        status: pci.status().to_string(),
        error,
        serial: None,
        modalias: pci.modalias.clone(),
        identified: pci.identified,
        properties,
    }
}

fn from_usb(ctx: &Context, usb: &UsbDevice) -> DeviceInfo {
    let mut properties = BTreeMap::new();
    if let Some(value) = usb.bus {
        properties.insert("bus".to_string(), value.to_string());
    }
    if let Some(value) = usb.device {
        properties.insert("device".to_string(), value.to_string());
    }
    if let Some(value) = usb.speed_mbps {
        properties.insert("speed_mbps".to_string(), value.to_string());
    }
    if let Some(value) = &usb.version {
        properties.insert("usb_version".to_string(), value.clone());
    }
    if let Some(value) = &usb.max_power {
        properties.insert("max_power".to_string(), value.clone());
    }
    if !usb.interfaces.is_empty() {
        let interfaces = usb
            .interfaces
            .iter()
            .map(|interface| match &interface.driver {
                Some(driver) => format!(
                    "{} {:02x}:{:02x}:{:02x} ({driver})",
                    interface.path, interface.class, interface.subclass, interface.protocol
                ),
                None => format!(
                    "{} {:02x}:{:02x}:{:02x} (unbound)",
                    interface.path, interface.class, interface.subclass, interface.protocol
                ),
            })
            .collect::<Vec<_>>()
            .join("; ");
        properties.insert("interfaces".to_string(), interfaces);
    }
    DeviceInfo {
        id: format!("usb:{}", usb.path),
        bus: "usb".to_string(),
        address: Some(usb.path.clone()),
        name: Some(usb.name()),
        vendor: usb
            .manufacturer
            .clone()
            .or_else(|| crate::hwdb::usb_vendor_name(usb.vendor_id)),
        vendor_id: Some(format!("{:04x}", usb.vendor_id)),
        device_id: Some(format!("{:04x}", usb.product_id)),
        class: Some(usb.class_name().to_string()),
        class_id: Some(format!("{:02x}", usb.device_class)),
        driver: usb.driver.clone(),
        driver_version: usb.driver_version.clone(),
        status: usb.status().to_string(),
        error: None,
        serial: usb.serial.as_ref().map(|value| ctx.privacy.serial(value)),
        modalias: None,
        identified: usb.identified,
        properties,
    }
}

fn from_platform(platform: &PlatformDevice) -> DeviceInfo {
    let mut properties = BTreeMap::new();
    if let Some(value) = &platform.modalias {
        properties.insert("modalias".to_string(), value.clone());
    }
    if let Some(value) = &platform.hid {
        properties.insert("hid".to_string(), value.clone());
    }
    if let Some(value) = &platform.uid {
        properties.insert("uid".to_string(), value.clone());
    }
    DeviceInfo {
        id: platform.id(),
        bus: platform.bus.clone(),
        address: Some(platform.name.clone()),
        name: Some(platform.name.clone()),
        vendor: None,
        vendor_id: None,
        device_id: None,
        class: Some(
            if platform.bus == "acpi" {
                "ACPI device"
            } else {
                "Platform device"
            }
            .to_string(),
        ),
        class_id: None,
        driver: platform.driver.clone(),
        driver_version: None,
        status: if platform.driver.is_some() {
            device_status::OK
        } else {
            device_status::UNBOUND
        }
        .to_string(),
        error: None,
        serial: None,
        modalias: platform.modalias.clone(),
        identified: None,
        properties,
    }
}
