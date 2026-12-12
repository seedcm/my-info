//! Map the CIM snapshot to the platform-neutral report model.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::context::Context;
use crate::hwdb;
use crate::model::{
    BatteryInfo, BatteryReport, BoardInfo, CacheInfo, CpuInfo, DeviceInfo, DiskInfo, DisplayInfo,
    DriverInfo, FirmwareInfo, GpuInfo, MemoryInfo, MemoryModule, MountInfo, NetworkInfo,
    ProcessInfo, Report, SensorInfo, SystemInfo, WindowInfo, device_status,
};
use crate::time;
use crate::util;

use super::ps;

pub fn system(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let os = ps::object(data, "os");
    let computer = ps::object(data, "computer");
    let bios = ps::object(data, "bios");
    let board = ps::object(data, "board");
    let enclosure = ps::object(data, "enclosure");

    let boot_epoch = os
        .and_then(|os| os.get("LastBootUpTime"))
        .and_then(ps::date_epoch);
    let now = time::unix_secs(ctx.now);
    let uptime = boot_epoch
        .filter(|boot| *boot > 0)
        .map(|boot| now.saturating_sub(boot) as u64);
    let boot_time = boot_epoch.and_then(epoch_to_iso);

    let manufacturer = field_string(computer, "Manufacturer");
    let model = field_string(computer, "Model");
    let virtualization = detect_virtualization(
        manufacturer.as_deref(),
        model.as_deref(),
        field_bool(computer, "HypervisorPresent"),
    );
    let fw_kind = match field_u64(Some(data), "firmware_type") {
        Some(1) => Some("BIOS".to_string()),
        Some(2) => Some("UEFI".to_string()),
        _ => None,
    };
    let firmware = FirmwareInfo {
        kind: fw_kind,
        vendor: field_string(bios, "Manufacturer"),
        version: field_string(bios, "SMBIOSBIOSVersion"),
        date: field_date(bios, "ReleaseDate"),
    };
    let board_info = BoardInfo {
        vendor: field_string(board, "Manufacturer"),
        name: field_string(board, "Product"),
        version: field_string(board, "Version"),
    };
    let chassis = enclosure
        .and_then(|enclosure| enclose_chassis(enclosure))
        .map(|code| hwdb::chassis_name(code as u32));
    let hostname = std::env::var("COMPUTERNAME")
        .ok()
        .filter(|value| !value.is_empty())
        .map(|value| ctx.privacy.hostname(value));

    report.system = Some(SystemInfo {
        hostname,
        name: field_string(os, "Caption"),
        version: match (field_string(os, "Version"), field_string(os, "BuildNumber")) {
            (Some(version), Some(build)) => Some(format!("{version} (build {build})")),
            (Some(version), None) => Some(version),
            _ => None,
        },
        kernel: field_string(os, "Version").map(|version| format!("Windows NT {version}")),
        uptime_seconds: uptime,
        boot_time,
        virtualization,
        firmware,
        board: board_info,
        chassis,
        timezone: field_string(Some(data), "timezone"),
    });
}

fn enclose_chassis(enclosure: &Value) -> Option<u64> {
    enclosure
        .get("ChassisTypes")
        .and_then(|value| match value {
            Value::Array(items) => items.first(),
            other => Some(other),
        })
        .and_then(ps::value_u64)
}

fn epoch_to_iso(epoch: i64) -> Option<String> {
    let epoch = u64::try_from(epoch).ok()?;
    let time = std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(epoch))?;
    Some(time::iso8601(time))
}

fn detect_virtualization(
    manufacturer: Option<&str>,
    model: Option<&str>,
    hypervisor: Option<bool>,
) -> Option<String> {
    let text =
        format!("{} {}", manufacturer.unwrap_or(""), model.unwrap_or("")).to_ascii_lowercase();
    for (needle, label) in [
        ("vmware", "VMware"),
        ("virtualbox", "VirtualBox"),
        ("innotek", "VirtualBox"),
        ("qemu", "QEMU/KVM"),
        ("kvm", "KVM"),
        ("xen", "Xen"),
        ("virtual machine", "Hyper-V"),
        ("hyper-v", "Hyper-V"),
        ("parallels", "Parallels"),
        ("amazon ec2", "Amazon EC2"),
        ("google compute", "Google Compute Engine"),
        ("openstack", "OpenStack"),
    ] {
        if text.contains(needle) {
            return Some(label.to_string());
        }
    }
    if hypervisor == Some(true) {
        return Some("Hypervisor present".to_string());
    }
    None
}

pub fn cpu(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let processors = ps::array(data, "processors");
    let computer = ps::object(data, "computer");
    let perf = ps::object(data, "perf");

    let model = processors
        .first()
        .and_then(|processor| ps::string(processor, "Name"));
    let vendor = processors
        .first()
        .and_then(|processor| ps::string(processor, "Manufacturer"));
    let physical_cores = processors
        .iter()
        .filter_map(|processor| ps::u64(processor, "NumberOfCores"))
        .sum::<u64>();
    let logical_sum = processors
        .iter()
        .filter_map(|processor| ps::u64(processor, "NumberOfLogicalProcessors"))
        .sum::<u64>();
    let logical_cores = field_u64(computer, "NumberOfLogicalProcessors")
        .filter(|value| *value > 0)
        .unwrap_or(logical_sum)
        .max(1) as usize;
    let sockets = if processors.is_empty() {
        None
    } else {
        Some(processors.len())
    };
    let max_mhz = processors
        .iter()
        .filter_map(|processor| ps::u64(processor, "MaxClockSpeed"))
        .max();
    let current_mhz: Vec<u64> = processors
        .iter()
        .filter_map(|processor| ps::u64(processor, "CurrentClockSpeed"))
        .filter(|value| *value > 0)
        .collect();
    let mut caches = BTreeMap::new();
    for processor in &processors {
        for (level, key) in [(2u32, "L2CacheSize"), (3, "L3CacheSize")] {
            if let Some(kib) = ps::u64(processor, key).filter(|value| *value > 0) {
                let bytes = kib.saturating_mul(1024);
                caches.entry((level, bytes)).or_insert(CacheInfo {
                    level: Some(level),
                    kind: Some("Unified".to_string()),
                    size_bytes: Some(bytes),
                });
            }
        }
    }

    report.cpu = Some(CpuInfo {
        model,
        vendor,
        architecture: std::env::consts::ARCH.to_string(),
        physical_cores: (physical_cores > 0).then_some(physical_cores as usize),
        logical_cores,
        sockets,
        max_mhz,
        current_mhz,
        usage_percent: perf
            .and_then(|perf| ps::f64(perf, "PercentProcessorTime"))
            .map(|value| value.clamp(0.0, 100.0) as f32),
        load_average: Vec::new(),
        cache: caches.into_values().collect(),
        features: Vec::new(),
        microcode: None,
        cores: Vec::new(),
    });
}

pub fn memory(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let os = ps::object(data, "os");
    let computer = ps::object(data, "computer");
    let total = field_u64(computer, "TotalPhysicalMemory")
        .or_else(|| field_u64(os, "TotalVisibleMemorySize").map(|value| value.saturating_mul(1024)))
        .unwrap_or(0);
    if total == 0 {
        return;
    }
    let available = field_u64(os, "FreePhysicalMemory")
        .map(|value| value.saturating_mul(1024))
        .unwrap_or(0)
        .min(total);
    let used = total.saturating_sub(available);

    let mut swap_total = 0;
    let mut swap_used = 0;
    for pagefile in ps::array(data, "pagefiles") {
        swap_total += ps::u64(pagefile, "AllocatedBaseSize")
            .unwrap_or(0)
            .saturating_mul(1024 * 1024);
        swap_used += ps::u64(pagefile, "CurrentUsage")
            .unwrap_or(0)
            .saturating_mul(1024 * 1024);
    }

    let mut modules = Vec::new();
    for module in ps::array(data, "memory_modules") {
        modules.push(MemoryModule {
            locator: ps::string(module, "DeviceLocator"),
            size_bytes: ps::u64(module, "Capacity"),
            speed_mt_s: ps::u64(module, "Speed"),
            configured_speed_mt_s: ps::u64(module, "ConfiguredClockSpeed"),
            manufacturer: ps::string(module, "Manufacturer"),
            part_number: ps::string(module, "PartNumber"),
            serial: ps::string(module, "SerialNumber").map(|value| _ctx.privacy.serial(value)),
            kind: ps::u64(module, "SMBIOSMemoryType")
                .map(|value| hwdb::memory_type_name(value as u16)),
        });
    }

    report.memory = Some(MemoryInfo {
        total_bytes: total,
        available_bytes: available,
        free_bytes: available,
        used_bytes: used,
        cached_bytes: None,
        buffers_bytes: None,
        percent_used: util::percent(used, total),
        swap_total_bytes: swap_total,
        swap_free_bytes: swap_total.saturating_sub(swap_used.min(swap_total)),
        swap_used_bytes: swap_used.min(swap_total),
        modules,
        numa: Vec::new(),
    });
}

pub fn gpu(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let mut gpus = Vec::new();
    for (index, video) in ps::array(data, "video").into_iter().enumerate() {
        let pnp = ps::string(video, "PNPDeviceID");
        let (vendor_id, device_id) = pnp.as_deref().map(hardware_ids).unwrap_or_default();
        let error_code = ps::u64(video, "ConfigManagerErrorCode");
        let status = match error_code {
            Some(28) => "unbound",
            Some(22) => "disabled",
            Some(code) if code > 0 => "error",
            _ => "ok",
        };
        let resolution = match (
            ps::u64(video, "CurrentHorizontalResolution"),
            ps::u64(video, "CurrentVerticalResolution"),
        ) {
            (Some(width), Some(height)) if width > 0 && height > 0 => {
                Some(format!("{width}x{height}"))
            }
            _ => None,
        };
        gpus.push(GpuInfo {
            id: pnp
                .as_deref()
                .map(|value| format!("pnp:{}", ctx.privacy.device_id(value)))
                .or_else(|| Some(format!("video:{index}"))),
            vendor: ps::string(video, "AdapterCompatibility"),
            vendor_id,
            device_id,
            model: ps::string(video, "Name"),
            driver: None,
            driver_version: ps::string(video, "DriverVersion"),
            memory_total_bytes: ps::u64(video, "AdapterRAM").filter(|value| *value > 0),
            memory_used_bytes: None,
            temperature_c: None,
            utilization_percent: None,
            resolution,
            status: Some(status.to_string()),
            identified: None,
        });
    }
    report.gpus = gpus;
}

pub fn storage(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let physical = ps::array(data, "physical_disks");
    let logical = ps::array(data, "logical_disks");
    let logical_map = ps::array(data, "logical_map");
    let mut disks = Vec::new();

    for disk in ps::array(data, "disk_drives") {
        let index = ps::u64(disk, "Index").unwrap_or(disks.len() as u64);
        let physical_disk = physical.iter().find(|physical| {
            ps::u64(physical, "DeviceId") == Some(index)
                || ps::string(physical, "DeviceId").and_then(|value| value.parse::<u64>().ok())
                    == Some(index)
        });
        let media_type = physical_disk.and_then(|value| ps::string(value, "MediaType"));
        let bus_type = physical_disk
            .and_then(|value| ps::string(value, "BusType"))
            .or_else(|| ps::string(disk, "InterfaceType"));
        let health = physical_disk.and_then(|value| ps::string(value, "HealthStatus"));
        let size = ps::u64(disk, "Size");
        let kind = match media_type.as_deref() {
            Some("SSD") => "ssd",
            Some("HDD") => "hdd",
            _ => match bus_type.as_deref() {
                Some("NVMe") => "nvme",
                Some("USB") => "usb",
                _ => "disk",
            },
        };
        let rotational = match media_type.as_deref() {
            Some("SSD") => Some(false),
            Some("HDD") => Some(true),
            _ => None,
        };
        let mut mounts = Vec::new();
        for map in &logical_map {
            if ps::u64(map, "DiskIndex") != Some(index) {
                continue;
            }
            let Some(drive) = ps::string(map, "Drive") else {
                continue;
            };
            let Some(logical_disk) = logical.iter().find(|candidate| {
                ps::string(candidate, "DeviceID").as_deref() == Some(drive.as_str())
            }) else {
                continue;
            };
            let total = ps::u64(logical_disk, "Size").unwrap_or(0);
            let free = ps::u64(logical_disk, "FreeSpace").unwrap_or(0);
            let used = total.saturating_sub(free);
            mounts.push(MountInfo {
                mount_point: format!("{drive}\\"),
                source: Some(drive.clone()),
                fs_type: ps::string(logical_disk, "FileSystem").unwrap_or_default(),
                total_bytes: (total > 0).then_some(total),
                free_bytes: Some(free),
                used_bytes: Some(used),
                percent_used: util::percent(used, total),
                read_only: false,
            });
        }
        mounts.sort_by(|left, right| left.mount_point.cmp(&right.mount_point));
        disks.push(DiskInfo {
            name: ps::string(disk, "Model").unwrap_or_else(|| format!("Disk {index}")),
            model: ps::string(disk, "Model"),
            serial: ps::string(disk, "SerialNumber").map(|value| ctx.privacy.serial(value)),
            size_bytes: size,
            kind: kind.to_string(),
            transport: bus_type,
            removable: media_type.as_deref() == Some("Unspecified")
                && ps::string(disk, "MediaType").as_deref() == Some("Removable Media"),
            read_only: false,
            rotational,
            health,
            device: Some(format!("\\\\.\\PHYSICALDRIVE{index}")),
            mountpoints: mounts,
        });
    }
    report.disks = disks;
}

pub fn network(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let configs = ps::array(data, "network_configs");
    let mut networks = Vec::new();
    for adapter in ps::array(data, "network_adapters") {
        let name = ps::string(adapter, "Name").unwrap_or_else(|| "Network adapter".to_string());
        let index = ps::u64(adapter, "InterfaceIndex");
        let config = index.and_then(|index| {
            configs
                .iter()
                .find(|config| ps::u64(config, "InterfaceIndex") == Some(index))
        });
        let connection_status = ps::u64(adapter, "NetConnectionStatus");
        let enabled = ps::boolean(adapter, "NetEnabled").unwrap_or(false);
        let state = match connection_status {
            Some(2) | Some(9) => "up",
            Some(0) | Some(7) => "down",
            _ if enabled => "up",
            _ => "down",
        };
        let kind = network_kind(&name, adapter);
        let ips = config
            .map(|config| ps::strings(config, "IPAddress"))
            .unwrap_or_default();
        let mut ipv4 = Vec::new();
        let mut ipv6 = Vec::new();
        for address in ips {
            if address.contains(':') {
                ipv6.push(ctx.privacy.ip(address));
            } else if address != "0.0.0.0" {
                ipv4.push(ctx.privacy.ip(address));
            }
        }
        ipv4.sort();
        ipv6.sort();
        let gateway = config
            .map(|config| ps::strings(config, "DefaultIPGateway"))
            .unwrap_or_default()
            .into_iter()
            .map(|value| ctx.privacy.ip(value))
            .collect();
        let speed = ps::u64(adapter, "Speed")
            .filter(|value| *value > 0)
            .map(|value| value / 1_000_000);
        networks.push(NetworkInfo {
            name,
            mac: ps::string(adapter, "MACAddress").map(|value| ctx.privacy.mac(value)),
            state: state.to_string(),
            kind,
            mtu: None,
            speed_mbps: speed,
            duplex: None,
            driver: None,
            ipv4,
            ipv6,
            gateway,
            rx_bytes: 0,
            tx_bytes: 0,
            rx_errors: 0,
            tx_errors: 0,
            rx_dropped: 0,
            tx_dropped: 0,
            wireless: None,
        });
    }
    networks.sort_by(|left, right| left.name.cmp(&right.name));
    report.networks = networks;
}

fn network_kind(name: &str, adapter: &Value) -> String {
    let adapter_type = ps::string(adapter, "AdapterType")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let lower = name.to_ascii_lowercase();
    if lower.contains("loopback") {
        "loopback".to_string()
    } else if adapter_type.contains("wireless")
        || adapter_type.contains("802.11")
        || lower.contains("wi-fi")
        || lower.contains("wlan")
    {
        "wifi".to_string()
    } else if lower.contains("virtual")
        || lower.contains("hyper-v")
        || lower.contains("vmware")
        || lower.contains("tap")
        || lower.contains("vpn")
    {
        "virtual".to_string()
    } else {
        "ethernet".to_string()
    }
}

pub fn display(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let mut displays = Vec::new();
    for (index, monitor) in ps::array(data, "monitors").into_iter().enumerate() {
        let pnp = ps::string(monitor, "PNPDeviceID");
        let width = ps::u64(monitor, "ScreenWidth").unwrap_or(0);
        let height = ps::u64(monitor, "ScreenHeight").unwrap_or(0);
        displays.push(DisplayInfo {
            connector: pnp
                .as_deref()
                .map(|value| _ctx.privacy.device_id(value))
                .unwrap_or_else(|| format!("monitor:{index}")),
            status: ps::string(monitor, "Status").unwrap_or_else(|| "unknown".to_string()),
            enabled: true,
            manufacturer: ps::string(monitor, "MonitorManufacturer"),
            model: ps::string(monitor, "Name").or_else(|| ps::string(monitor, "MonitorType")),
            serial: None,
            year: None,
            week: None,
            width_cm: None,
            height_cm: None,
            resolution: (width > 0 && height > 0).then(|| format!("{width}x{height}")),
            refresh_hz: None,
        });
    }
    if displays.is_empty() {
        for (index, video) in ps::array(data, "video").into_iter().enumerate() {
            let width = ps::u64(video, "CurrentHorizontalResolution").unwrap_or(0);
            let height = ps::u64(video, "CurrentVerticalResolution").unwrap_or(0);
            displays.push(DisplayInfo {
                connector: format!("video:{index}"),
                status: "connected".to_string(),
                enabled: true,
                manufacturer: ps::string(video, "AdapterCompatibility"),
                model: ps::string(video, "Name"),
                resolution: (width > 0 && height > 0).then(|| format!("{width}x{height}")),
                refresh_hz: ps::u64(video, "CurrentRefreshRate").map(|value| value as f64),
                ..DisplayInfo::default()
            });
        }
    }
    report.displays = displays;
}

pub fn battery(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let mut devices = Vec::new();
    let mut ac_online = None;
    for battery in ps::array(data, "batteries") {
        let status_code = ps::u64(battery, "BatteryStatus");
        let status = status_code.map(battery_status);
        if let Some(code) = status_code {
            if matches!(code, 2 | 3 | 6 | 7 | 8 | 9) {
                ac_online = Some(true);
            } else if matches!(code, 1 | 4 | 5) && ac_online.is_none() {
                ac_online = Some(false);
            }
        }
        let runtime = ps::u64(battery, "EstimatedRunTime")
            .filter(|minutes| *minutes > 0 && *minutes < 100_000)
            .map(|minutes| minutes.saturating_mul(60));
        devices.push(BatteryInfo {
            name: ps::string(battery, "Name").unwrap_or_else(|| "Battery".to_string()),
            status: status.map(str::to_string),
            capacity_percent: ps::u64(battery, "EstimatedChargeRemaining")
                .map(|value| (value as f64).clamp(0.0, 100.0)),
            health_percent: None,
            energy_now_wh: None,
            energy_full_wh: None,
            power_w: None,
            voltage_v: ps::u64(battery, "DesignVoltage").map(|value| value as f64 / 1000.0),
            cycle_count: None,
            time_remaining_seconds: runtime,
            technology: ps::u64(battery, "Chemistry").map(chemistry_name),
            model: None,
            manufacturer: None,
            serial: None,
        });
    }
    if !devices.is_empty() || ac_online.is_some() {
        report.battery = Some(BatteryReport { ac_online, devices });
    }
}

fn battery_status(code: u64) -> &'static str {
    match code {
        1 => "Discharging",
        2 => "AC connected",
        3 => "Full",
        4 => "Low",
        5 => "Critical",
        6 | 7 | 8 | 9 => "Charging",
        11 => "Partially charged",
        _ => "Unknown",
    }
}

fn chemistry_name(code: u64) -> String {
    match code {
        1 => "Other",
        2 => "Unknown",
        3 => "Lead acid",
        4 => "Nickel cadmium",
        5 => "Nickel metal hydride",
        6 => "Lithium-ion",
        7 => "Lithium polymer",
        8 => "Zinc air",
        _ => "Unknown",
    }
    .to_string()
}

pub fn sensor(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let mut sensors = Vec::new();
    for zone in ps::array(data, "thermal_zones") {
        let Some(raw) = ps::u64(zone, "CurrentTemperature") else {
            continue;
        };
        let celsius = raw as f64 / 10.0 - 273.15;
        if !(-40.0..=200.0).contains(&celsius) {
            continue;
        }
        sensors.push(SensorInfo {
            kind: "temperature".to_string(),
            name: ps::string(zone, "InstanceName")
                .unwrap_or_else(|| "ACPI thermal zone".to_string()),
            chip: Some("ACPI".to_string()),
            value: celsius,
            unit: "°C".to_string(),
            min: None,
            max: None,
            crit: None,
            source: Some("wmi".to_string()),
        });
    }
    report.sensors = sensors;
}

pub fn device(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let drivers: HashMap<String, &Value> = ps::array(data, "signed_drivers")
        .into_iter()
        .filter_map(|driver| ps::string(driver, "DeviceID").map(|id| (id, driver)))
        .collect();
    let mut devices = Vec::new();
    for entity in ps::array(data, "pnp_devices") {
        let Some(raw_id) = ps::string(entity, "DeviceID") else {
            continue;
        };
        let sanitized = ctx.privacy.device_id(&raw_id);
        let bus = raw_id
            .split('\\')
            .next()
            .unwrap_or("pnp")
            .to_ascii_lowercase();
        let name = ps::string(entity, "Name");
        let code = ps::u64(entity, "ConfigManagerErrorCode");
        let status_text = ps::string(entity, "Status");
        let (status, error) = device_state(code, status_text.as_deref());
        let driver = ps::string(entity, "Service");
        let driver_version = drivers
            .get(&raw_id)
            .and_then(|driver| ps::string(driver, "DriverVersion"));
        let (vendor_id, device_id) = hardware_ids(&raw_id);
        let identified = name
            .as_deref()
            .map(|name| !name.is_empty() && !name.to_ascii_lowercase().contains("unknown"))
            .or(Some(false));
        let mut properties = BTreeMap::new();
        if let Some(code) = code {
            properties.insert("error_code".to_string(), code.to_string());
        }
        if let Some(status) = status_text {
            properties.insert("status".to_string(), status);
        }
        if let Some(class) = ps::string(entity, "PNPClass") {
            properties.insert("pnp_class".to_string(), class);
        }
        if let Some(service) = driver.clone() {
            properties.insert("service".to_string(), service);
        }
        devices.push(DeviceInfo {
            id: format!("{bus}:{sanitized}"),
            bus,
            address: Some(sanitized),
            name,
            vendor: ps::string(entity, "Manufacturer"),
            vendor_id,
            device_id,
            class: ps::string(entity, "PNPClass"),
            class_id: None,
            driver,
            driver_version,
            status: status.to_string(),
            error,
            serial: None,
            modalias: None,
            identified,
            properties,
        });
    }
    if devices.len() > ctx.device_limit {
        report.note(format!(
            "Device inventory truncated to {} entries (of {}).",
            ctx.device_limit,
            devices.len()
        ));
        devices.truncate(ctx.device_limit);
    }
    report.devices = devices;
}

pub fn driver(_ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(_ctx);
    let data = &snapshot.data;
    let mut grouped: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for driver in ps::array(data, "signed_drivers") {
        let name = ps::string(driver, "DeviceName")
            .or_else(|| ps::string(driver, "InfName"))
            .or_else(|| ps::string(driver, "DeviceClass"))
            .unwrap_or_else(|| "Signed driver".to_string());
        let version = ps::string(driver, "DriverVersion").unwrap_or_default();
        let provider = ps::string(driver, "DriverProviderName").unwrap_or_default();
        *grouped.entry((name, version, provider)).or_insert(0) += 1;
    }
    let mut drivers = Vec::new();
    for ((name, version, provider), devices) in grouped {
        drivers.push(DriverInfo {
            name,
            kind: "windows".to_string(),
            version: (!version.is_empty()).then_some(version),
            vendor: (!provider.is_empty()).then_some(provider),
            devices,
            loaded: true,
        });
    }
    for driver in ps::array(data, "system_drivers") {
        let Some(name) = ps::string(driver, "Name") else {
            continue;
        };
        drivers.push(DriverInfo {
            name,
            kind: "kernel".to_string(),
            version: None,
            vendor: None,
            devices: 0,
            loaded: true,
        });
    }
    drivers.sort_by(|left, right| {
        right
            .devices
            .cmp(&left.devices)
            .then_with(|| left.name.cmp(&right.name))
    });
    report.drivers = drivers;
}

pub(super) fn device_state(
    code: Option<u64>,
    status: Option<&str>,
) -> (&'static str, Option<String>) {
    match code {
        Some(28) => (device_status::UNBOUND, Some(error_code_text(28))),
        Some(22) => (device_status::DISABLED, Some(error_code_text(22))),
        Some(0) | None => match status {
            Some("OK") => (device_status::OK, None),
            Some("Error") | Some("Degraded") => (
                device_status::ERROR,
                Some("device reports an error".to_string()),
            ),
            Some("Unknown") => (device_status::UNKNOWN, None),
            _ => (device_status::UNKNOWN, None),
        },
        Some(code) if code > 0 => (device_status::ERROR, Some(error_code_text(code))),
        _ => (device_status::UNKNOWN, None),
    }
}

pub(super) fn error_code_text(code: u64) -> String {
    match code {
        1 => "device is not configured correctly",
        3 => "out of memory",
        10 => "device cannot start",
        12 => "not enough resources",
        14 => "restart required",
        18 => "drivers must be reinstalled",
        19 => "registry problem",
        22 => "device is disabled",
        28 => "drivers are not installed",
        31 => "device is not working properly",
        32 => "driver is disabled",
        37 => "driver failed to initialize",
        39 => "driver is missing or corrupt",
        43 => "driver reported a failure",
        44 | 45 => "device is not present",
        _ => return format!("configuration error code {code}"),
    }
    .to_string()
}

/// Extract PCI/USB vendor and device IDs from a Windows PnP device path.
pub(super) fn hardware_ids(value: &str) -> (Option<String>, Option<String>) {
    let upper = value.to_ascii_uppercase();
    let find = |key: &str| {
        let start = upper.find(key)? + key.len();
        let id = upper.get(start..start + 4)?;
        if id.chars().all(|ch| ch.is_ascii_hexdigit()) {
            Some(id.to_ascii_lowercase())
        } else {
            None
        }
    };
    if upper.contains("VEN_") {
        (find("VEN_"), find("DEV_"))
    } else if upper.contains("VID_") {
        (find("VID_"), find("PID_"))
    } else {
        (None, None)
    }
}

pub fn app(ctx: &Context, report: &mut Report) {
    let snapshot = ps::snapshot(ctx);
    let data = &snapshot.data;
    let processes = ps::array(data, "processes");
    let now = time::unix_secs(ctx.now);

    let mut parent_by_pid = HashMap::new();
    for process in &processes {
        let Some(pid) = ps::u64(process, "Id").and_then(|value| u32::try_from(value).ok()) else {
            continue;
        };
        if let Some(parent) = ps::u64(process, "ParentProcessId")
            .and_then(|value| u32::try_from(value).ok())
            .filter(|parent| *parent != 0 && *parent != pid)
        {
            parent_by_pid.insert(pid, parent);
        }
    }

    let mut roots = Vec::new();
    let mut selected = HashSet::new();
    let mut depths: HashMap<u32, u32> = HashMap::new();
    if !ctx.targets.is_empty() {
        let mut excluded = HashSet::new();
        let mut ancestor = std::process::id();
        while excluded.insert(ancestor) {
            match parent_by_pid.get(&ancestor) {
                Some(parent) => ancestor = *parent,
                None => break,
            }
        }

        let mut matched = Vec::new();
        for process in &processes {
            let Some(pid) = ps::u64(process, "Id").and_then(|value| u32::try_from(value).ok())
            else {
                continue;
            };
            if ctx.targets.pids.contains(&pid) {
                matched.push(pid);
                continue;
            }
            if excluded.contains(&pid) {
                continue;
            }
            let name = ps::string(process, "ProcessName").unwrap_or_else(|| format!("pid {pid}"));
            let path = ps::string(process, "Path");
            let title = ps::string(process, "MainWindowTitle").filter(|value| !value.is_empty());
            let command = command_text(ctx, &name, path.as_deref());
            if ctx
                .targets
                .matches(pid, &name, &command, Some(&name), title.as_deref())
            {
                matched.push(pid);
            }
        }
        let matched_set: HashSet<u32> = matched.iter().copied().collect();
        let tree_mode = ctx.monitor || ctx.targets.children != crate::inspect::ChildPolicy::None;
        for pid in matched {
            if tree_mode && !ctx.targets.pids.contains(&pid) {
                let mut parent = parent_by_pid.get(&pid).copied();
                let mut has_matched_ancestor = false;
                while let Some(value) = parent {
                    if matched_set.contains(&value) {
                        has_matched_ancestor = true;
                        break;
                    }
                    parent = parent_by_pid.get(&value).copied();
                }
                if has_matched_ancestor {
                    continue;
                }
            }
            if !roots.contains(&pid) {
                roots.push(pid);
                depths.insert(pid, 0);
            }
        }

        selected = roots.iter().copied().collect();
        if ctx.targets.children != crate::inspect::ChildPolicy::None {
            let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
            for (pid, parent) in &parent_by_pid {
                children.entry(*parent).or_default().push(*pid);
            }
            let mut queue: Vec<(u32, u32)> = roots.iter().map(|pid| (*pid, 0)).collect();
            while let Some((parent, depth)) = queue.pop() {
                let next = depth.saturating_add(1);
                if !ctx.targets.children.includes(next) {
                    continue;
                }
                if let Some(items) = children.get(&parent) {
                    for child in items {
                        if selected.insert(*child) {
                            depths.insert(*child, next);
                            queue.push((*child, next));
                        }
                    }
                }
            }
        }
    }

    let mut rows: Vec<(ProcessInfo, Vec<WindowInfo>)> = Vec::new();
    for process in processes {
        let Some(pid) = ps::u64(process, "Id").and_then(|value| u32::try_from(value).ok()) else {
            continue;
        };
        if !ctx.targets.is_empty() && !selected.contains(&pid) {
            continue;
        }
        let name = ps::string(process, "ProcessName").unwrap_or_else(|| format!("pid {pid}"));
        let path = ps::string(process, "Path");
        let title = ps::string(process, "MainWindowTitle").filter(|value| !value.is_empty());
        let command = command_text(ctx, &name, path.as_deref());
        let cpu_seconds = ps::f64(process, "CPU");
        let started = process.get("StartTime").and_then(ps::date_epoch);
        let elapsed = started
            .filter(|start| *start > 0)
            .map(|start| (now as i64).saturating_sub(start))
            .filter(|seconds| *seconds > 0);
        let cpu_percent = cpu_seconds
            .zip(elapsed)
            .map(|(seconds, elapsed)| (seconds / elapsed as f64 * 100.0) as f32)
            .filter(|value| value.is_finite());
        let mut windows = Vec::new();
        if let Some(title) = &title {
            windows.push(WindowInfo {
                id: format!("win:{pid}"),
                title: util::sanitize_line(&ctx.privacy.title(title)),
                class: Some(name.clone()),
                application: Some(name.clone()),
                pid: Some(pid),
                workspace: None,
                monitor: None,
                x: None,
                y: None,
                width: None,
                height: None,
                refresh_hz: None,
                focused: false,
                mapped: true,
                hidden: false,
            });
        }
        rows.push((
            ProcessInfo {
                pid,
                name: name.clone(),
                application: Some(name),
                user: None,
                state: Some(
                    if ps::boolean(process, "Responding").unwrap_or(true) {
                        "running"
                    } else {
                        "not responding"
                    }
                    .to_string(),
                ),
                cpu_percent,
                cpu_time_ms: cpu_seconds.map(|value| (value * 1000.0) as u64),
                memory_bytes: ps::u64(process, "WorkingSet64"),
                virtual_bytes: ps::u64(process, "PrivateMemorySize64"),
                threads: ps::u64(process, "ThreadCount")
                    .and_then(|value| u32::try_from(value).ok()),
                started_at: started.map(|epoch| {
                    time::iso8601(
                        std::time::UNIX_EPOCH + std::time::Duration::from_secs(epoch.max(0) as u64),
                    )
                }),
                command: Some(command),
                parent_pid: parent_by_pid.get(&pid).copied(),
                depth: if ctx.monitor || ctx.targets.children != crate::inspect::ChildPolicy::None {
                    depths.get(&pid).copied()
                } else {
                    None
                },
                window_count: 0,
            },
            windows,
        ));
    }

    let limit = ctx.device_limit;
    if ctx.monitor || ctx.targets.children != crate::inspect::ChildPolicy::None {
        rows.sort_by(|left, right| {
            left.0
                .depth
                .unwrap_or(0)
                .cmp(&right.0.depth.unwrap_or(0))
                .then_with(|| left.0.pid.cmp(&right.0.pid))
        });
    } else {
        rows.sort_by(|left, right| {
            right
                .0
                .cpu_percent
                .unwrap_or(0.0)
                .total_cmp(&left.0.cpu_percent.unwrap_or(0.0))
                .then_with(|| right.0.memory_bytes.cmp(&left.0.memory_bytes))
        });
    }
    rows.truncate(limit);
    let selected_pids: HashSet<u32> = rows.iter().map(|(process, _)| process.pid).collect();
    for (process, windows) in &mut rows {
        process.window_count = windows.len();
        report.windows.extend(windows.drain(..));
    }
    report.processes = rows.into_iter().map(|(process, _)| process).collect();
    if !ctx.targets.is_empty() {
        report
            .windows
            .retain(|window| window.pid.is_some_and(|pid| selected_pids.contains(&pid)));
    }
    if ctx.monitor {
        report.monitor = Some(crate::model::MonitorInfo {
            targets: ctx.targets.describe(),
            roots: roots.clone(),
            children: ctx.targets.children.label(),
        });
    }
    report
        .windows
        .sort_by(|left, right| left.title.cmp(&right.title));
}

fn command_text(ctx: &Context, name: &str, path: Option<&str>) -> String {
    if ctx.privacy.mode == crate::privacy::PrivacyMode::Strict && !ctx.privacy.reveal {
        return "<redacted>".to_string();
    }
    ctx.privacy.path(path.unwrap_or(name))
}

fn field_string(object: Option<&Value>, key: &str) -> Option<String> {
    object.and_then(|object| ps::string(object, key))
}

fn field_u64(object: Option<&Value>, key: &str) -> Option<u64> {
    object.and_then(|object| ps::u64(object, key))
}

fn field_bool(object: Option<&Value>, key: &str) -> Option<bool> {
    object.and_then(|object| ps::boolean(object, key))
}

fn field_date(object: Option<&Value>, key: &str) -> Option<String> {
    object.and_then(|object| ps::date(object, key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_hardware_ids() {
        assert_eq!(
            hardware_ids("PCI\\VEN_10DE&DEV_1C82&SUBSYS_00000000&REV_A1\\4&1234"),
            (Some("10de".to_string()), Some("1c82".to_string()))
        );
        assert_eq!(
            hardware_ids("USB\\VID_1D6B&PID_0002\\0001"),
            (Some("1d6b".to_string()), Some("0002".to_string()))
        );
    }

    #[test]
    fn maps_error_codes() {
        assert_eq!(
            device_state(Some(28), Some("Error")).0,
            device_status::UNBOUND
        );
        assert_eq!(
            device_state(Some(22), Some("Error")).0,
            device_status::DISABLED
        );
        assert_eq!(device_state(Some(0), Some("OK")).0, device_status::OK);
        assert_eq!(error_code_text(28), "drivers are not installed");
    }
}
