//! Hardware ID databases and friendly names.
//!
//! `pci.ids` and `usb.ids` are optional. When present they are parsed once per
//! process; otherwise a small built-in vendor map and the raw hexadecimal IDs
//! are used. Missing databases are never treated as a device problem.

use std::collections::HashMap;
use std::sync::OnceLock;

/// A parsed `pci.ids` or `usb.ids` style database.
#[derive(Debug, Default)]
pub struct IdDatabase {
    vendors: HashMap<u16, String>,
    devices: HashMap<u32, String>,
}

impl IdDatabase {
    pub fn vendor(&self, vendor: u16) -> Option<&str> {
        self.vendors.get(&vendor).map(String::as_str)
    }

    pub fn device(&self, vendor: u16, device: u16) -> Option<&str> {
        self.devices
            .get(&device_key(vendor, device))
            .map(String::as_str)
    }

    pub fn known_vendor(&self, vendor: u16) -> bool {
        self.vendors.contains_key(&vendor)
    }

    pub fn known_device(&self, vendor: u16, device: u16) -> bool {
        self.devices.contains_key(&device_key(vendor, device))
    }
}

const fn device_key(vendor: u16, device: u16) -> u32 {
    ((vendor as u32) << 16) | device as u32
}

static PCI_IDS: OnceLock<Option<IdDatabase>> = OnceLock::new();
static USB_IDS: OnceLock<Option<IdDatabase>> = OnceLock::new();

/// Loaded PCI database, if one is installed.
pub fn pci_ids() -> Option<&'static IdDatabase> {
    PCI_IDS
        .get_or_init(|| {
            let paths = std::env::var_os("MI_PCI_IDS")
                .map(|path| vec![std::path::PathBuf::from(path)])
                .unwrap_or_else(default_pci_paths);
            load_first(&paths)
        })
        .as_ref()
}

/// Loaded USB database, if one is installed.
pub fn usb_ids() -> Option<&'static IdDatabase> {
    USB_IDS
        .get_or_init(|| {
            let paths = std::env::var_os("MI_USB_IDS")
                .map(|path| vec![std::path::PathBuf::from(path)])
                .unwrap_or_else(default_usb_paths);
            load_first(&paths)
        })
        .as_ref()
}

fn default_pci_paths() -> Vec<std::path::PathBuf> {
    [
        "/usr/share/hwdata/pci.ids",
        "/usr/share/misc/pci.ids",
        "/usr/share/pci.ids",
        "/var/lib/pciutils/pci.ids",
        "/usr/local/share/hwdata/pci.ids",
    ]
    .into_iter()
    .map(std::path::PathBuf::from)
    .collect()
}

fn default_usb_paths() -> Vec<std::path::PathBuf> {
    [
        "/usr/share/hwdata/usb.ids",
        "/usr/share/misc/usb.ids",
        "/var/lib/usbutils/usb.ids",
        "/usr/share/usb.ids",
        "/usr/local/share/hwdata/usb.ids",
    ]
    .into_iter()
    .map(std::path::PathBuf::from)
    .collect()
}

fn load_first(paths: &[std::path::PathBuf]) -> Option<IdDatabase> {
    for path in paths {
        if let Ok(text) = std::fs::read_to_string(path) {
            return Some(parse_ids(&text));
        }
    }
    None
}

/// Parse the common subset of `pci.ids` and `usb.ids`.
///
/// * no indentation: vendor line
/// * one tab: device line
/// * two tabs: subsystem or interface line (ignored)
fn parse_ids(text: &str) -> IdDatabase {
    let mut database = IdDatabase::default();
    let mut current_vendor: Option<u16> = None;

    for raw_line in text.lines() {
        let line = raw_line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('C') || line.starts_with("R ") || line.starts_with('S') {
            continue;
        }

        let tab_count = line.chars().take_while(|&ch| ch == '\t').count();
        let content = line.trim_start_matches('\t');
        if content.len() < 5 {
            continue;
        }
        let (id_part, name_part) = match content.split_once(char::is_whitespace) {
            Some((id, name)) => (id, name.trim()),
            None => (content, ""),
        };
        if name_part.is_empty()
            || id_part.len() != 4
            || !id_part.chars().all(|ch| ch.is_ascii_hexdigit())
        {
            continue;
        }
        let Ok(id) = u16::from_str_radix(id_part, 16) else {
            continue;
        };

        match tab_count {
            0 => {
                database
                    .vendors
                    .entry(id)
                    .or_insert_with(|| name_part.to_string());
                current_vendor = Some(id);
            }
            1 => {
                if let Some(vendor) = current_vendor {
                    database
                        .devices
                        .entry(device_key(vendor, id))
                        .or_insert_with(|| name_part.to_string());
                }
            }
            _ => {}
        }
    }

    database
}

fn builtin_pci_vendor(vendor: u16) -> Option<&'static str> {
    Some(match vendor {
        0x8086 => "Intel",
        0x1002 | 0x1022 => "AMD",
        0x10de => "NVIDIA",
        0x14e4 => "Broadcom",
        0x10ec => "Realtek",
        0x168c => "Qualcomm Atheros",
        0x17cb => "Qualcomm",
        0x1af4 | 0x1b36 => "Red Hat",
        0x15ad => "VMware",
        0x80ee => "VirtualBox",
        0x1234 => "QEMU",
        0x106b => "Apple",
        0x19e5 => "Huawei",
        0x1d17 => "Zhaoxin",
        0x1d0f => "Amazon",
        0x1ae0 => "Google",
        0x1414 => "Microsoft",
        0x1a03 => "ASPEED",
        0x1b21 => "ASMedia",
        0x1b4b => "Marvell",
        0x1b73 => "Fresco Logic",
        0x1912 => "Renesas",
        0x1106 => "VIA",
        0x10b9 => "ALi",
        0x103c => "HP",
        0x1028 => "Dell",
        0x1043 => "ASUSTeK",
        0x1462 => "MSI",
        0x1458 => "Gigabyte",
        0x1849 => "ASRock",
        0x17aa => "Lenovo",
        0x0b05 => "ASUSTeK",
        0x1c5c => "SK hynix",
        0x1344 => "Micron",
        0x144d => "Samsung",
        0x1bb1 => "Seagate",
        0x1c58 => "Western Digital",
        0x8087 => "Intel",
        0x0e11 => "Compaq",
        0x1014 => "IBM",
        0x108e => "Sun",
        0x1f17 => "NVIDIA",
        _ => return None,
    })
}

fn builtin_usb_vendor(vendor: u16) -> Option<&'static str> {
    Some(match vendor {
        0x8087 => "Intel",
        0x0bda => "Realtek",
        0x05ac => "Apple",
        0x046d => "Logitech",
        0x045e => "Microsoft",
        0x04f2 => "Chicony",
        0x0489 => "Foxconn",
        0x04ca => "Lite-On",
        0x0cf3 => "Qualcomm Atheros",
        0x0e8d => "MediaTek",
        0x2717 => "Xiaomi",
        0x12d1 => "Huawei",
        0x04e8 => "Samsung",
        0x18d1 => "Google",
        0x17ef => "Lenovo",
        0x0bc2 => "Seagate",
        0x1058 => "Western Digital",
        0x0781 => "SanDisk",
        0x0951 => "Kingston",
        0x1bcf => "Sunplus",
        0x1d6b => "Linux Foundation",
        0x2109 => "VIA Labs",
        0x0b05 => "ASUSTeK",
        0x0a5c => "Broadcom",
        0x413c => "Dell",
        0x1a40 => "Terminus",
        0x05e3 => "Genesys Logic",
        _ => return None,
    })
}

/// Friendly PCI vendor name.
pub fn pci_vendor_name(vendor: u16) -> Option<String> {
    if vendor == 0 || vendor == 0xffff {
        return None;
    }
    pci_ids()
        .and_then(|db| db.vendor(vendor))
        .map(str::to_string)
        .or_else(|| builtin_pci_vendor(vendor).map(str::to_string))
}

/// Friendly PCI device name, without the vendor prefix.
pub fn pci_device_name(vendor: u16, device: u16) -> Option<String> {
    if device == 0 || device == 0xffff {
        return None;
    }
    pci_ids()?.device(vendor, device).map(str::to_string)
}

/// Friendly USB vendor name.
pub fn usb_vendor_name(vendor: u16) -> Option<String> {
    if vendor == 0 || vendor == 0xffff {
        return None;
    }
    usb_ids()
        .and_then(|db| db.vendor(vendor))
        .map(str::to_string)
        .or_else(|| builtin_usb_vendor(vendor).map(str::to_string))
}

/// Friendly USB product name.
pub fn usb_product_name(vendor: u16, product: u16) -> Option<String> {
    if product == 0 || product == 0xffff {
        return None;
    }
    usb_ids()?.device(vendor, product).map(str::to_string)
}

/// Human PCI class name.
pub fn pci_class_name(class: u8, subclass: u8) -> String {
    let specific = match (class, subclass) {
        (0x01, 0x08) => Some("NVM Express controller"),
        (0x01, 0x06) => Some("SATA controller"),
        (0x01, 0x07) => Some("SATA controller"),
        (0x01, 0x00) => Some("SCSI storage controller"),
        (0x02, 0x00) => Some("Ethernet controller"),
        (0x02, 0x80) => Some("Network controller"),
        (0x03, 0x00) => Some("VGA compatible controller"),
        (0x03, 0x02) => Some("3D controller"),
        (0x04, 0x03) => Some("Audio device"),
        (0x04, 0x01) => Some("Multimedia audio controller"),
        (0x05, 0x00) => Some("RAM memory"),
        (0x06, 0x00) => Some("Host bridge"),
        (0x06, 0x01) => Some("ISA bridge"),
        (0x06, 0x04) => Some("PCI bridge"),
        (0x06, 0x05) => Some("Memory controller"),
        (0x06, 0x80) => Some("Bridge"),
        (0x07, 0x00) => Some("Serial controller"),
        (0x08, 0x06) => Some("SATA controller"),
        (0x09, 0x00) => Some("Keyboard controller"),
        (0x0b, 0x00) => Some("Processor"),
        (0x0c, 0x03) => Some("USB controller"),
        (0x0c, 0x05) => Some("SMBus"),
        (0x0d, 0x00) => Some("Network controller"),
        (0x0d, 0x11) => Some("Bluetooth controller"),
        (0x10, 0x00) => Some("Encryption controller"),
        (0x12, 0x00) => Some("Processing accelerator"),
        (0x13, 0x00) => Some("Instrumentation controller"),
        (0x40, 0x00) => Some("Coprocessor"),
        _ => None,
    };
    if let Some(name) = specific {
        return name.to_string();
    }
    let base = match class {
        0x00 => "Unclassified",
        0x01 => "Mass storage controller",
        0x02 => "Network controller",
        0x03 => "Display controller",
        0x04 => "Multimedia controller",
        0x05 => "Memory controller",
        0x06 => "Bridge",
        0x07 => "Communication controller",
        0x08 => "Generic system peripheral",
        0x09 => "Input device controller",
        0x0a => "Docking station",
        0x0b => "Processor",
        0x0c => "Serial bus controller",
        0x0d => "Wireless controller",
        0x0e => "Intelligent controller",
        0x0f => "Satellite controller",
        0x10 => "Encryption controller",
        0x11 => "Signal processing controller",
        0x12 => "Processing accelerator",
        0x13 => "Non-essential instrumentation",
        0x40 => "Coprocessor",
        0xff => "Unassigned class",
        _ => return format!("PCI class 0x{class:02x}"),
    };
    format!("{base} (0x{class:02x}/0x{subclass:02x})")
}

/// Human USB class name.
pub fn usb_class_name(class: u8) -> &'static str {
    match class {
        0x00 => "Defined at interface level",
        0x01 => "Audio",
        0x02 => "Communications",
        0x03 => "Human interface device",
        0x05 => "Physical",
        0x06 => "Image",
        0x07 => "Printer",
        0x08 => "Mass storage",
        0x09 => "Hub",
        0x0a => "CDC data",
        0x0b => "Smart card",
        0x0d => "Content security",
        0x0e => "Video",
        0x0f => "Personal healthcare",
        0x10 => "Audio/video",
        0x11 => "Billboard",
        0x12 => "USB-C bridge",
        0xdc => "Diagnostic",
        0xe0 => "Wireless",
        0xef => "Miscellaneous",
        0xfe => "Application specific",
        0xff => "Vendor specific",
        _ => "Unknown",
    }
}

/// DMI chassis type.
pub fn chassis_name(code: u32) -> String {
    let name = match code & 0x7f {
        1 => "Other",
        2 => "Unknown",
        3 => "Desktop",
        4 => "Low-profile desktop",
        5 => "Pizza box",
        6 => "Mini tower",
        7 => "Tower",
        8 => "Portable",
        9 => "Laptop",
        10 => "Notebook",
        11 => "Handheld",
        12 => "Docking station",
        13 => "All-in-one",
        14 => "Sub-notebook",
        15 => "Space-saving",
        16 => "Lunch box",
        17 => "Main server",
        18 => "Expansion chassis",
        19 => "Sub-chassis",
        20 => "Bus expansion chassis",
        21 => "Peripheral chassis",
        22 => "RAID chassis",
        23 => "Rack mount chassis",
        24 => "Sealed-case PC",
        25 => "Multi-system chassis",
        26 => "Compact PCI",
        27 => "Advanced TCA",
        28 => "Blade",
        29 => "Blade enclosure",
        30 => "Tablet",
        31 => "Convertible",
        32 => "Detachable",
        33 => "IoT gateway",
        34 => "Embedded PC",
        35 => "Mini PC",
        36 => "Stick PC",
        _ => return format!("Chassis type {code}"),
    };
    name.to_string()
}

/// SMBIOS memory type code.
pub fn memory_type_name(code: u16) -> String {
    let name = match code {
        0x01 => "Other",
        0x02 => "Unknown",
        0x03 => "DRAM",
        0x04 => "EDRAM",
        0x05 => "VRAM",
        0x06 => "SRAM",
        0x07 => "RAM",
        0x08 => "ROM",
        0x09 => "Flash",
        0x0a => "EEPROM",
        0x0b => "FEPROM",
        0x0c => "EPROM",
        0x0d => "CDRAM",
        0x0e => "3DRAM",
        0x0f => "SDRAM",
        0x10 => "SGRAM",
        0x11 => "RDRAM",
        0x12 => "DDR",
        0x13 => "DDR2",
        0x14 => "DDR2 FB-DIMM",
        0x18 => "DDR3",
        0x1a => "DDR4",
        0x1b => "LPDDR",
        0x1c => "LPDDR2",
        0x1d => "LPDDR3",
        0x1e => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        0x24 => "HBM2",
        0x25 => "HBM3",
        _ => return format!("Memory type 0x{code:02x}"),
    };
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"# sample
8086  Intel Corporation
	0a04  Haswell-ULT Thermal Subsystem
	1234  Sample device
1002  Advanced Micro Devices, Inc. [AMD/ATI]
	164c  Sample GPU
C 03  Display controller
	00  VGA compatible controller
"#;

    #[test]
    fn parses_ids() {
        let db = parse_ids(SAMPLE);
        assert_eq!(db.vendor(0x8086), Some("Intel Corporation"));
        assert_eq!(
            db.device(0x8086, 0x0a04),
            Some("Haswell-ULT Thermal Subsystem")
        );
        assert_eq!(db.device(0x8086, 0x1234), Some("Sample device"));
        assert!(db.known_vendor(0x1002));
        assert!(db.known_device(0x1002, 0x164c));
        assert!(!db.known_device(0x1002, 0xffff));
    }

    #[test]
    fn class_names_are_specific() {
        assert_eq!(pci_class_name(0x03, 0x00), "VGA compatible controller");
        assert_eq!(pci_class_name(0x01, 0x08), "NVM Express controller");
        assert!(pci_class_name(0x03, 0x80).contains("Display controller"));
        assert_eq!(usb_class_name(0x03), "Human interface device");
        assert_eq!(usb_class_name(0x09), "Hub");
    }

    #[test]
    fn chassis_and_memory_names() {
        assert_eq!(chassis_name(10), "Notebook");
        assert_eq!(chassis_name(30), "Tablet");
        assert_eq!(memory_type_name(0x1a), "DDR4");
        assert_eq!(memory_type_name(0x22), "DDR5");
    }

    #[test]
    fn builtin_vendors_exist() {
        assert!(pci_vendor_name(0x8086).unwrap().contains("Intel"));
        assert!(usb_vendor_name(0x1d6b).unwrap().contains("Linux"));
        assert_eq!(pci_vendor_name(0xffff), None);
    }
}
