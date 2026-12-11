//! Renderer-neutral view of a report.

use crate::diagnostics;
use crate::items;
use crate::lang::Language;
use crate::model::Report;
use crate::sections::Level;
use crate::time;
use crate::util;

use super::RenderOptions;

#[derive(Debug, Clone, Default)]
pub struct View {
    pub title: String,
    pub subtitle: Vec<String>,
    pub sections: Vec<SectionView>,
    pub notes: Vec<String>,
    pub quiet: bool,
    pub lock: bool,
    pub language: Language,
}

#[derive(Debug, Clone, Default)]
pub struct SectionView {
    pub key: String,
    pub title: String,
    pub fields: Vec<(String, String)>,
    pub tables: Vec<TableView>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TableView {
    pub title: Option<String>,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

const ORDER: [(&str, &str); 14] = [
    ("system", "System"),
    ("cpu", "CPU"),
    ("memory", "Memory"),
    ("gpu", "GPU"),
    ("disk", "Disks"),
    ("network", "Network"),
    ("display", "Displays"),
    ("sensor", "Sensors"),
    ("battery", "Battery"),
    ("device", "Devices"),
    ("driver", "Drivers"),
    ("app", "Applications"),
    ("problem", "Problems"),
    ("health", "Health"),
];

pub fn build(report: &Report, options: &RenderOptions) -> View {
    let mut view = View {
        title: "my-info".to_string(),
        subtitle: vec![
            format!(
                "{} · {} · {}",
                report.platform.family, report.platform.arch, report.platform.backend
            ),
            format!(
                "{} · {}",
                report.generated_at,
                options
                    .language
                    .label(&format!("privacy: {}", report.privacy))
            ),
        ],
        sections: Vec::new(),
        notes: if options.quiet {
            Vec::new()
        } else {
            report.notes.clone()
        },
        quiet: options.quiet,
        lock: options.lock,
        language: options.language,
    };

    let requested: Vec<&str> = report.sections.iter().map(String::as_str).collect();
    let limit = row_limit(report.level.as_str(), options.level);
    for (key, title) in ORDER {
        if !requested.contains(&key) && !requested.is_empty() {
            continue;
        }
        let section = build_section(report, key, title, options, limit);
        view.sections.push(section);
    }

    if view.sections.is_empty() {
        view.sections.push(SectionView {
            key: "empty".to_string(),
            title: "No data".to_string(),
            messages: vec!["No sections were requested.".to_string()],
            ..SectionView::default()
        });
    }
    sanitize_view(&mut view);
    view
}

/// Neutralise terminal/control characters in values coming from hardware,
/// filesystem paths or the kernel before any renderer sees them.
fn sanitize_view(view: &mut View) {
    for section in &mut view.sections {
        for (_, value) in &mut section.fields {
            *value = util::sanitize_line(value);
        }
        for table in &mut section.tables {
            for row in &mut table.rows {
                for cell in row {
                    *cell = util::sanitize_line(cell);
                }
            }
        }
        for message in &mut section.messages {
            *message = util::sanitize_line(message);
        }
    }
    for note in &mut view.notes {
        *note = util::sanitize_line(note);
    }
}

fn apply_items(section: &mut SectionView, key: &str, options: &RenderOptions) {
    let selected: Vec<&items::ItemSpec> = options
        .items
        .iter()
        .filter_map(|qualified| {
            items::ITEMS
                .iter()
                .find(|item| items::qualified(item) == *qualified && item.section.name() == key)
        })
        .collect();
    if selected.is_empty() {
        return;
    }

    let field_set: std::collections::BTreeSet<&str> = selected
        .iter()
        .flat_map(|item| item.fields.iter().copied())
        .collect();
    section
        .fields
        .retain(|(label, _)| field_set.contains(label.as_str()));

    let mut kept = Vec::new();
    for mut table in section.tables.drain(..) {
        let title = table.title.as_deref().unwrap_or("");
        let specs: Vec<&items::ItemSpec> = selected
            .iter()
            .copied()
            .filter(|item| item.tables.contains(&title))
            .collect();
        if specs.is_empty() {
            continue;
        }

        let all_columns = specs.iter().any(|item| item.columns.is_empty());
        if !all_columns {
            let columns: std::collections::BTreeSet<&str> = specs
                .iter()
                .flat_map(|item| item.columns.iter().copied())
                .collect();
            let indices: Vec<usize> = table
                .columns
                .iter()
                .enumerate()
                .filter(|(_, column)| columns.contains(column.as_str()))
                .map(|(index, _)| index)
                .collect();
            if indices.is_empty() {
                continue;
            }
            table.columns = indices
                .iter()
                .filter_map(|index| table.columns.get(*index).cloned())
                .collect();
            table.rows = table
                .rows
                .iter()
                .map(|row| {
                    indices
                        .iter()
                        .filter_map(|index| row.get(*index).cloned())
                        .collect()
                })
                .collect();
        }

        let all_rows = specs.iter().any(|item| item.rows.is_empty());
        if !all_rows {
            let filters: Vec<(&str, &str)> = specs
                .iter()
                .flat_map(|item| item.rows.iter().copied())
                .collect();
            table.rows.retain(|row| {
                filters.iter().any(|(column, value)| {
                    table
                        .columns
                        .iter()
                        .position(|name| name == column)
                        .and_then(|index| row.get(index))
                        .is_some_and(|cell| cell.eq_ignore_ascii_case(value))
                })
            });
        }
        kept.push(table);
    }
    section.tables = kept;
}

fn translate_section(section: &mut SectionView, language: Language) {
    section.title = language.label(&section.title);
    for (label, _) in &mut section.fields {
        *label = language.label(label);
    }
    for table in &mut section.tables {
        if let Some(title) = &mut table.title {
            *title = language.label(title);
        }
        for column in &mut table.columns {
            *column = language.label(column);
        }
    }
    for message in &mut section.messages {
        *message = language.label(message);
    }
}

fn row_limit(reported: &str, requested: Level) -> usize {
    let level = Level::from_name(reported).unwrap_or(requested);
    match level {
        Level::Brief => 3,
        Level::Normal => 200,
        Level::Detail => 1_000,
        Level::All => usize::MAX,
    }
}

fn build_section(
    report: &Report,
    key: &str,
    title: &str,
    options: &RenderOptions,
    limit: usize,
) -> SectionView {
    let mut section = SectionView {
        key: key.to_string(),
        title: title.to_string(),
        ..SectionView::default()
    };
    match key {
        "system" => build_system(report, &mut section),
        "cpu" => build_cpu(report, &mut section, limit),
        "memory" => build_memory(report, &mut section, limit),
        "gpu" => build_gpu(report, &mut section, limit),
        "disk" => build_disks(report, &mut section, limit),
        "network" => build_network(report, &mut section, options, limit),
        "display" => build_displays(report, &mut section, limit),
        "sensor" => build_sensors(report, &mut section, limit),
        "battery" => build_battery(report, &mut section, limit),
        "device" => build_devices(report, &mut section, options, limit),
        "driver" => build_drivers(report, &mut section, options, limit),
        "app" => build_app(report, &mut section, options, limit),
        "problem" => build_problems(report, &mut section, options, limit),
        "health" => build_health(report, &mut section),
        _ => section.messages.push("Unknown section.".to_string()),
    }
    apply_items(&mut section, key, options);
    translate_section(&mut section, options.language);
    if options.quiet {
        section.title = String::new();
    }
    section
}

fn build_system(report: &Report, section: &mut SectionView) {
    let Some(system) = &report.system else {
        section
            .messages
            .push("System information is not available.".to_string());
        return;
    };
    field(section, "Hostname", system.hostname.clone());
    field(section, "OS", system.name.clone());
    field(section, "Version", system.version.clone());
    field(section, "Kernel", system.kernel.clone());
    field(section, "Architecture", Some(report.platform.arch.clone()));
    field(
        section,
        "Uptime",
        system.uptime_seconds.map(time::format_duration),
    );
    field(section, "Boot time", system.boot_time.clone());
    field(section, "Virtualization", system.virtualization.clone());
    let firmware = join_parts(&[
        system.firmware.kind.clone(),
        system.firmware.vendor.clone(),
        system.firmware.version.clone(),
        system.firmware.date.clone(),
    ]);
    field(section, "Firmware", firmware);
    let board = join_parts(&[
        system.board.vendor.clone(),
        system.board.name.clone(),
        system.board.version.clone(),
    ]);
    field(section, "Board", board);
    field(section, "Chassis", system.chassis.clone());
    field(section, "Timezone", system.timezone.clone());
}

fn build_cpu(report: &Report, section: &mut SectionView, limit: usize) {
    let Some(cpu) = &report.cpu else {
        section
            .messages
            .push("CPU information is not available.".to_string());
        return;
    };
    field(section, "Model", cpu.model.clone());
    field(section, "Vendor", cpu.vendor.clone());
    field(section, "Architecture", Some(cpu.architecture.clone()));
    field(
        section,
        "Cores",
        Some(format!(
            "{} physical / {} logical",
            cpu.physical_cores
                .map(|value| value.to_string())
                .unwrap_or_else(|| "?".to_string()),
            cpu.logical_cores
        )),
    );
    field(
        section,
        "Sockets",
        cpu.sockets.map(|value| value.to_string()),
    );
    field(
        section,
        "Max frequency",
        cpu.max_mhz.map(|value| format!("{value} MHz")),
    );
    field(
        section,
        "Usage",
        cpu.usage_percent.map(|value| format!("{value:.1}%")),
    );
    if cpu.usage_percent.is_none() {
        section
            .messages
            .push("CPU utilisation is not available (sampling may be disabled).".to_string());
    }
    field(
        section,
        "Load average",
        (!cpu.load_average.is_empty()).then(|| {
            cpu.load_average
                .iter()
                .map(|value| format!("{value:.2}"))
                .collect::<Vec<_>>()
                .join(" / ")
        }),
    );
    let caches = cpu
        .cache
        .iter()
        .filter_map(|cache| {
            let size = cache.size_bytes?;
            let kind = cache.kind.clone().unwrap_or_default();
            Some(format!(
                "L{} {} {}",
                cache.level.unwrap_or(0),
                kind,
                util::format_bytes(size)
            ))
        })
        .collect::<Vec<_>>();
    field(
        section,
        "Caches",
        (!caches.is_empty()).then(|| caches.join(", ")),
    );
    field(
        section,
        "Features",
        (!cpu.features.is_empty()).then(|| cpu.features.join(" ")),
    );
    field(section, "Microcode", cpu.microcode.clone());

    if !cpu.cores.is_empty() {
        let rows: Vec<Vec<String>> = cpu
            .cores
            .iter()
            .filter(|core| core.online)
            .map(|core| {
                vec![
                    core.id.to_string(),
                    core.core_id
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    core.package_id
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    core.current_mhz
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    if core.online { "yes" } else { "no" }.to_string(),
                ]
            })
            .collect();
        let mut table = TableView {
            title: Some("Logical processors".to_string()),
            columns: vec![
                "CPU".to_string(),
                "Core".to_string(),
                "Package".to_string(),
                "MHz".to_string(),
                "Online".to_string(),
            ],
            rows,
        };
        truncate_table(&mut table, section, limit);
        section.tables.push(table);
    }
}

fn build_memory(report: &Report, section: &mut SectionView, limit: usize) {
    let Some(memory) = &report.memory else {
        section
            .messages
            .push("Memory information is not available.".to_string());
        return;
    };
    field(
        section,
        "Total",
        Some(util::format_bytes(memory.total_bytes)),
    );
    field(section, "Used", Some(util::format_bytes(memory.used_bytes)));
    field(
        section,
        "Available",
        Some(util::format_bytes(memory.available_bytes)),
    );
    field(
        section,
        "Usage",
        memory.percent_used.map(|value| format!("{value:.1}%")),
    );
    field(
        section,
        "Cached",
        memory.cached_bytes.map(util::format_bytes),
    );
    field(
        section,
        "Buffers",
        memory.buffers_bytes.map(util::format_bytes),
    );
    field(
        section,
        "Swap",
        Some(format!(
            "{} used / {} total",
            util::format_bytes(memory.swap_used_bytes),
            util::format_bytes(memory.swap_total_bytes)
        )),
    );
    if !memory.modules.is_empty() {
        let rows = memory
            .modules
            .iter()
            .map(|module| {
                vec![
                    module.locator.clone().unwrap_or_else(|| "-".to_string()),
                    module
                        .size_bytes
                        .map(util::format_bytes)
                        .unwrap_or_else(|| "-".to_string()),
                    module
                        .speed_mt_s
                        .map(|value| format!("{value} MT/s"))
                        .unwrap_or_else(|| "-".to_string()),
                    module
                        .manufacturer
                        .clone()
                        .unwrap_or_else(|| "-".to_string()),
                    module.kind.clone().unwrap_or_else(|| "-".to_string()),
                ]
            })
            .collect();
        let mut table = TableView {
            title: Some("Modules".to_string()),
            columns: vec![
                "Locator".to_string(),
                "Size".to_string(),
                "Speed".to_string(),
                "Manufacturer".to_string(),
                "Type".to_string(),
            ],
            rows,
        };
        truncate_table(&mut table, section, limit);
        section.tables.push(table);
    }
    if !memory.numa.is_empty() {
        let rows = memory
            .numa
            .iter()
            .map(|node| {
                vec![
                    node.id.to_string(),
                    node.total_bytes
                        .map(util::format_bytes)
                        .unwrap_or_else(|| "-".to_string()),
                    node.free_bytes
                        .map(util::format_bytes)
                        .unwrap_or_else(|| "-".to_string()),
                    node.cpus.clone().unwrap_or_else(|| "-".to_string()),
                ]
            })
            .collect();
        section.tables.push(TableView {
            title: Some("NUMA nodes".to_string()),
            columns: vec![
                "Node".to_string(),
                "Total".to_string(),
                "Free".to_string(),
                "CPUs".to_string(),
            ],
            rows,
        });
    }
}

fn build_gpu(report: &Report, section: &mut SectionView, limit: usize) {
    if report.gpus.is_empty() {
        section
            .messages
            .push("GPU information is not available.".to_string());
        return;
    }
    let rows = report
        .gpus
        .iter()
        .map(|gpu| {
            vec![
                gpu.model
                    .clone()
                    .unwrap_or_else(|| "Unknown GPU".to_string()),
                gpu.vendor.clone().unwrap_or_else(|| "-".to_string()),
                gpu.driver.clone().unwrap_or_else(|| "-".to_string()),
                gpu.driver_version
                    .clone()
                    .unwrap_or_else(|| "-".to_string()),
                gpu.memory_total_bytes
                    .map(util::format_bytes)
                    .unwrap_or_else(|| "-".to_string()),
                gpu.temperature_c
                    .map(|value| format!("{value:.0} °C"))
                    .unwrap_or_else(|| "-".to_string()),
                gpu.utilization_percent
                    .map(|value| format!("{value:.0}%"))
                    .unwrap_or_else(|| "-".to_string()),
                gpu.resolution.clone().unwrap_or_else(|| "-".to_string()),
                gpu.status.clone().unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    let mut table = TableView {
        title: None,
        columns: vec![
            "Model".to_string(),
            "Vendor".to_string(),
            "Driver".to_string(),
            "Version".to_string(),
            "VRAM".to_string(),
            "Temp".to_string(),
            "Util".to_string(),
            "Resolution".to_string(),
            "Status".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_disks(report: &Report, section: &mut SectionView, limit: usize) {
    if report.disks.is_empty() {
        section
            .messages
            .push("Disk information is not available.".to_string());
        return;
    }
    let rows = report
        .disks
        .iter()
        .map(|disk| {
            vec![
                disk.name.clone(),
                disk.model.clone().unwrap_or_else(|| "-".to_string()),
                disk.size_bytes
                    .map(util::format_bytes)
                    .unwrap_or_else(|| "-".to_string()),
                disk.kind.clone(),
                disk.health.clone().unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    let mut table = TableView {
        title: None,
        columns: vec![
            "Disk".to_string(),
            "Model".to_string(),
            "Size".to_string(),
            "Type".to_string(),
            "Health".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);

    let mut rows = Vec::new();
    for disk in &report.disks {
        for mount in &disk.mountpoints {
            rows.push(vec![
                disk.name.clone(),
                mount.mount_point.clone(),
                mount.fs_type.clone(),
                mount
                    .total_bytes
                    .map(util::format_bytes)
                    .unwrap_or_else(|| "-".to_string()),
                mount
                    .free_bytes
                    .map(util::format_bytes)
                    .unwrap_or_else(|| "-".to_string()),
                mount
                    .percent_used
                    .map(|value| format!("{value:.0}%"))
                    .unwrap_or_else(|| "-".to_string()),
            ]);
        }
    }
    if !rows.is_empty() {
        let mut table = TableView {
            title: Some("Mounts".to_string()),
            columns: vec![
                "Disk".to_string(),
                "Mount".to_string(),
                "FS".to_string(),
                "Total".to_string(),
                "Free".to_string(),
                "Used".to_string(),
            ],
            rows,
        };
        // The default summary is deliberately short, but showing only the
        // first three mounts hides useful filesystems such as /boot or /DATA.
        let mount_limit = if limit == 3 { 8 } else { limit };
        truncate_table(&mut table, section, mount_limit);
        section.tables.push(table);
    }
}

fn build_network(
    report: &Report,
    section: &mut SectionView,
    options: &RenderOptions,
    limit: usize,
) {
    if report.networks.is_empty() {
        section
            .messages
            .push("Network information is not available.".to_string());
        return;
    }
    let detailed = Level::from_name(&report.level)
        .unwrap_or(options.level)
        .at_least(Level::Detail)
        || options
            .items
            .iter()
            .any(|item| item.starts_with("network."));
    let mut rows = Vec::new();
    for network in &report.networks {
        let mut row = vec![
            network.name.clone(),
            network.state.clone(),
            network.kind.clone(),
            network.ipv4.join(", "),
            network.mac.clone().unwrap_or_else(|| "-".to_string()),
        ];
        if detailed {
            row.extend([
                network.ipv6.join(", "),
                network
                    .speed_mbps
                    .map(|value| format!("{value} Mbps"))
                    .unwrap_or_else(|| "-".to_string()),
                util::format_bytes(network.rx_bytes),
                util::format_bytes(network.tx_bytes),
            ]);
        }
        rows.push(row);
    }
    let mut columns = vec![
        "Interface".to_string(),
        "State".to_string(),
        "Type".to_string(),
        "IPv4".to_string(),
        "MAC".to_string(),
    ];
    if detailed {
        columns.extend([
            "IPv6".to_string(),
            "Speed".to_string(),
            "RX".to_string(),
            "TX".to_string(),
        ]);
    }
    let mut table = TableView {
        title: None,
        columns,
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);

    let wireless: Vec<Vec<String>> = report
        .networks
        .iter()
        .filter_map(|network| {
            let info = network.wireless.as_ref()?;
            Some(vec![
                network.name.clone(),
                info.quality
                    .map(|value| format!("{value}%"))
                    .unwrap_or_else(|| "-".to_string()),
                info.signal_dbm
                    .map(|value| format!("{value} dBm"))
                    .unwrap_or_else(|| "-".to_string()),
                info.noise_dbm
                    .map(|value| format!("{value} dBm"))
                    .unwrap_or_else(|| "-".to_string()),
            ])
        })
        .collect();
    if !wireless.is_empty() {
        let mut table = TableView {
            title: Some("Wireless".to_string()),
            columns: vec![
                "Interface".to_string(),
                "Quality".to_string(),
                "Signal".to_string(),
                "Noise".to_string(),
            ],
            rows: wireless,
        };
        truncate_table(&mut table, section, limit);
        section.tables.push(table);
    }
}

fn build_displays(report: &Report, section: &mut SectionView, limit: usize) {
    if report.displays.is_empty() {
        section
            .messages
            .push("Display information is not available.".to_string());
        return;
    }
    let rows = report
        .displays
        .iter()
        .map(|display| {
            vec![
                display.connector.clone(),
                display.status.clone(),
                display
                    .manufacturer
                    .clone()
                    .unwrap_or_else(|| "-".to_string()),
                display.model.clone().unwrap_or_else(|| "-".to_string()),
                display
                    .resolution
                    .clone()
                    .unwrap_or_else(|| "-".to_string()),
                display
                    .refresh_hz
                    .map(|value| format!("{value:.1} Hz"))
                    .unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    let mut table = TableView {
        title: None,
        columns: vec![
            "Connector".to_string(),
            "Status".to_string(),
            "Vendor".to_string(),
            "Model".to_string(),
            "Resolution".to_string(),
            "Refresh".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_sensors(report: &Report, section: &mut SectionView, limit: usize) {
    if report.sensors.is_empty() {
        section
            .messages
            .push("Sensor information is not available.".to_string());
        return;
    }
    let rows = report
        .sensors
        .iter()
        .map(|sensor| {
            vec![
                sensor.kind.clone(),
                sensor.chip.clone().unwrap_or_else(|| "-".to_string()),
                sensor.name.clone(),
                format!("{:.2} {}", sensor.value, sensor.unit),
                sensor
                    .crit
                    .map(|value| format!("{value:.1} {}", sensor.unit))
                    .unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    let mut table = TableView {
        title: None,
        columns: vec![
            "Kind".to_string(),
            "Chip".to_string(),
            "Sensor".to_string(),
            "Value".to_string(),
            "Critical".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_battery(report: &Report, section: &mut SectionView, limit: usize) {
    let Some(battery) = &report.battery else {
        section.messages.push("No battery is present.".to_string());
        return;
    };
    field(
        section,
        "AC power",
        battery
            .ac_online
            .map(|online| if online { "connected" } else { "disconnected" }.to_string()),
    );
    if battery.devices.is_empty() {
        section
            .messages
            .push("No battery devices were reported.".to_string());
        return;
    }
    let rows = battery
        .devices
        .iter()
        .map(|device| {
            vec![
                device.name.clone(),
                device.status.clone().unwrap_or_else(|| "-".to_string()),
                device
                    .capacity_percent
                    .map(|value| format!("{value:.0}%"))
                    .unwrap_or_else(|| "-".to_string()),
                device
                    .health_percent
                    .map(|value| format!("{value:.0}%"))
                    .unwrap_or_else(|| "-".to_string()),
                device
                    .power_w
                    .map(|value| format!("{value:.1} W"))
                    .unwrap_or_else(|| "-".to_string()),
                device
                    .time_remaining_seconds
                    .map(time::format_duration)
                    .unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    let mut table = TableView {
        title: None,
        columns: vec![
            "Battery".to_string(),
            "Status".to_string(),
            "Charge".to_string(),
            "Health".to_string(),
            "Power".to_string(),
            "Remaining".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_devices(
    report: &Report,
    section: &mut SectionView,
    options: &RenderOptions,
    limit: usize,
) {
    if report.devices.is_empty() {
        section
            .messages
            .push("No devices were reported.".to_string());
        return;
    }
    let detailed = Level::from_name(&report.level)
        .unwrap_or(options.level)
        .at_least(Level::Detail)
        || options.items.iter().any(|item| item.starts_with("device."));
    let mut columns = vec![
        "Bus".to_string(),
        "Device".to_string(),
        "IDs".to_string(),
        "Driver".to_string(),
        "Status".to_string(),
    ];
    if detailed {
        columns = vec![
            "Bus".to_string(),
            "Address".to_string(),
            "Device".to_string(),
            "IDs".to_string(),
            "Driver".to_string(),
            "Version".to_string(),
            "Status".to_string(),
            "Error".to_string(),
        ];
    }
    let mut rows: Vec<Vec<String>> = report
        .devices
        .iter()
        .map(|device| {
            let mut row = vec![
                device.bus.clone(),
                device
                    .name
                    .clone()
                    .unwrap_or_else(|| "(unnamed)".to_string()),
                match (&device.vendor_id, &device.device_id) {
                    (Some(vendor), Some(product)) => format!("{vendor}:{product}"),
                    _ => "-".to_string(),
                },
                device.driver.clone().unwrap_or_else(|| "-".to_string()),
                device.status.clone(),
            ];
            if detailed {
                row = vec![
                    device.bus.clone(),
                    device.address.clone().unwrap_or_else(|| device.id.clone()),
                    device
                        .name
                        .clone()
                        .unwrap_or_else(|| "(unnamed)".to_string()),
                    match (&device.vendor_id, &device.device_id) {
                        (Some(vendor), Some(product)) => format!("{vendor}:{product}"),
                        _ => "-".to_string(),
                    },
                    device.driver.clone().unwrap_or_else(|| "-".to_string()),
                    device
                        .driver_version
                        .clone()
                        .unwrap_or_else(|| "-".to_string()),
                    device.status.clone(),
                    device.error.clone().unwrap_or_default(),
                ];
            }
            row
        })
        .collect();
    if let Some(filter) = &options.filter {
        rows.retain(|row| {
            row.iter()
                .any(|cell| util::contains_ignore_case(cell, filter))
        });
    }
    if rows.is_empty() {
        section
            .messages
            .push("No devices match the filter.".to_string());
        return;
    }
    let mut table = TableView {
        title: None,
        columns,
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_drivers(
    report: &Report,
    section: &mut SectionView,
    options: &RenderOptions,
    limit: usize,
) {
    if report.drivers.is_empty() {
        section
            .messages
            .push("No drivers were reported.".to_string());
        return;
    }
    let mut rows: Vec<Vec<String>> = report
        .drivers
        .iter()
        .map(|driver| {
            vec![
                driver.name.clone(),
                driver.kind.clone(),
                driver.version.clone().unwrap_or_else(|| "-".to_string()),
                driver.vendor.clone().unwrap_or_else(|| "-".to_string()),
                driver.devices.to_string(),
                if driver.loaded { "yes" } else { "no" }.to_string(),
            ]
        })
        .collect();
    if let Some(filter) = &options.filter {
        rows.retain(|row| {
            row.iter()
                .any(|cell| util::contains_ignore_case(cell, filter))
        });
    }
    if rows.is_empty() {
        section
            .messages
            .push("No drivers match the filter.".to_string());
        return;
    }
    let mut table = TableView {
        title: None,
        columns: vec![
            "Driver".to_string(),
            "Kind".to_string(),
            "Version".to_string(),
            "Vendor".to_string(),
            "Devices".to_string(),
            "Loaded".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);
}

fn build_app(report: &Report, section: &mut SectionView, options: &RenderOptions, limit: usize) {
    if report.processes.is_empty() && report.windows.is_empty() {
        section.messages.push(
            "Process and window information is not available (try --process, --window or --pid)."
                .to_string(),
        );
        return;
    }

    if !report.processes.is_empty() {
        let mut rows: Vec<Vec<String>> = report
            .processes
            .iter()
            .map(|process| {
                vec![
                    process.pid.to_string(),
                    process.name.clone(),
                    process
                        .application
                        .clone()
                        .unwrap_or_else(|| "-".to_string()),
                    process
                        .cpu_percent
                        .map(|value| format!("{value:.1}%"))
                        .unwrap_or_else(|| "-".to_string()),
                    process
                        .memory_bytes
                        .map(util::format_bytes)
                        .unwrap_or_else(|| "-".to_string()),
                    process.state.clone().unwrap_or_else(|| "-".to_string()),
                    process
                        .threads
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    process
                        .started_at
                        .clone()
                        .unwrap_or_else(|| "-".to_string()),
                    process.window_count.to_string(),
                    process.command.clone().unwrap_or_else(|| "-".to_string()),
                ]
            })
            .collect();
        if let Some(filter) = &options.filter {
            rows.retain(|row| {
                row.iter()
                    .any(|cell| util::contains_ignore_case(cell, filter))
            });
        }
        if rows.is_empty() {
            section
                .messages
                .push("No processes match the filter.".to_string());
        } else {
            let mut table = TableView {
                title: Some("Processes".to_string()),
                columns: vec![
                    "PID".to_string(),
                    "Process".to_string(),
                    "Application".to_string(),
                    "CPU".to_string(),
                    "Memory".to_string(),
                    "State".to_string(),
                    "Threads".to_string(),
                    "Started".to_string(),
                    "Windows".to_string(),
                    "Command".to_string(),
                ],
                rows,
            };
            truncate_table(&mut table, section, limit);
            section.tables.push(table);
        }
    }

    if !report.windows.is_empty() {
        let mut rows: Vec<Vec<String>> = report
            .windows
            .iter()
            .map(|window| {
                let geometry = match (window.x, window.y, window.width, window.height) {
                    (Some(x), Some(y), Some(width), Some(height)) => {
                        format!("{x},{y} {width}x{height}")
                    }
                    _ => "-".to_string(),
                };
                vec![
                    window.id.clone(),
                    window
                        .application
                        .clone()
                        .or_else(|| window.class.clone())
                        .unwrap_or_else(|| "-".to_string()),
                    window.title.clone(),
                    window
                        .pid
                        .map(|pid| pid.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    window.workspace.clone().unwrap_or_else(|| "-".to_string()),
                    window.monitor.clone().unwrap_or_else(|| "-".to_string()),
                    geometry,
                    if window.focused { "yes" } else { "no" }.to_string(),
                ]
            })
            .collect();
        if let Some(filter) = &options.filter {
            rows.retain(|row| {
                row.iter()
                    .any(|cell| util::contains_ignore_case(cell, filter))
            });
        }
        if rows.is_empty() {
            section
                .messages
                .push("No windows match the filter.".to_string());
        } else {
            let mut table = TableView {
                title: Some("Windows".to_string()),
                columns: vec![
                    "ID".to_string(),
                    "Application".to_string(),
                    "Title".to_string(),
                    "PID".to_string(),
                    "Workspace".to_string(),
                    "Monitor".to_string(),
                    "Geometry".to_string(),
                    "Focused".to_string(),
                ],
                rows,
            };
            truncate_table(&mut table, section, limit);
            section.tables.push(table);
        }
    }
}

fn build_problems(
    report: &Report,
    section: &mut SectionView,
    options: &RenderOptions,
    limit: usize,
) {
    if report.problems.is_empty() {
        section.messages.push("No problems detected.".to_string());
        return;
    }
    let mut rows: Vec<Vec<String>> = report
        .problems
        .iter()
        .map(|problem| {
            vec![
                problem.severity.clone(),
                problem.code.clone(),
                problem.title.clone(),
                problem.device.clone().unwrap_or_else(|| "-".to_string()),
                problem.detail.clone().unwrap_or_else(|| "-".to_string()),
            ]
        })
        .collect();
    if let Some(filter) = &options.filter {
        rows.retain(|row| {
            row.iter()
                .any(|cell| util::contains_ignore_case(cell, filter))
        });
    }
    if rows.is_empty() {
        section
            .messages
            .push("No problems match the filter.".to_string());
        return;
    }
    let mut table = TableView {
        title: None,
        columns: vec![
            "Severity".to_string(),
            "Code".to_string(),
            "Problem".to_string(),
            "Device".to_string(),
            "Detail".to_string(),
        ],
        rows,
    };
    truncate_table(&mut table, section, limit);
    section.tables.push(table);

    let detailed = Level::from_name(&report.level)
        .unwrap_or(options.level)
        .at_least(Level::Detail)
        || options.items.iter().any(|item| item == "problem.inspect");
    if detailed {
        let mut seen = std::collections::BTreeSet::new();
        let mut rows = Vec::new();
        for problem in &report.problems {
            if !seen.insert(problem.code.clone()) {
                continue;
            }
            let commands = diagnostics::inspect_commands(&problem.code, problem.device.as_deref());
            rows.push(vec![
                problem.code.clone(),
                commands.join("  ·  "),
                diagnostics::inspect_hint(&problem.code),
            ]);
        }
        if !rows.is_empty() {
            let mut table = TableView {
                title: Some("Inspect".to_string()),
                columns: vec![
                    "Code".to_string(),
                    "Commands".to_string(),
                    "Hint".to_string(),
                ],
                rows,
            };
            truncate_table(&mut table, section, limit);
            section.tables.push(table);
        }
        section
            .messages
            .push("Run 'mi problem -d' or 'mi explain <code>' for inspection steps.".to_string());
    } else {
        section
            .messages
            .push("Run 'mi problem -d' or 'mi explain <code>' for inspection steps.".to_string());
    }
}

fn build_health(report: &Report, section: &mut SectionView) {
    let Some(health) = &report.health else {
        section
            .messages
            .push("Health information is not available.".to_string());
        return;
    };
    field(section, "Status", Some(health.status.clone()));
    field(section, "Critical", Some(health.criticals.to_string()));
    field(section, "Warnings", Some(health.warnings.to_string()));
    if health.issues > 0 {
        section
            .messages
            .push("Run 'mi problem -d' or 'mi explain <code>' for details.".to_string());
    }
    if !health.checks.is_empty() {
        section.tables.push(TableView {
            title: Some("Checks".to_string()),
            columns: vec![
                "Check".to_string(),
                "Status".to_string(),
                "Summary".to_string(),
            ],
            rows: health
                .checks
                .iter()
                .map(|check| {
                    vec![
                        check.code.clone(),
                        check.status.clone(),
                        check.summary.clone(),
                    ]
                })
                .collect(),
        });
    }
}

fn field(section: &mut SectionView, label: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        section.fields.push((label.to_string(), value));
    }
}

fn join_parts(parts: &[Option<String>]) -> Option<String> {
    let values: Vec<String> = parts
        .iter()
        .flatten()
        .filter(|value| !value.is_empty())
        .cloned()
        .collect();
    (!values.is_empty()).then(|| values.join(" · "))
}

fn truncate_table(table: &mut TableView, section: &mut SectionView, limit: usize) {
    let total = table.rows.len();
    if total > limit {
        table.rows.truncate(limit);
        section
            .messages
            .push(format!("Showing {limit} of {total} rows."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Health, Problem, Report, SystemInfo};

    #[test]
    fn builds_sections_in_order() {
        let report = Report {
            sections: vec!["problem".to_string(), "system".to_string()],
            system: Some(SystemInfo {
                hostname: Some("h***".to_string()),
                ..SystemInfo::default()
            }),
            problems: vec![Problem::new("test", "warning", "Example")],
            ..Report::default()
        };
        let view = build(&report, &RenderOptions::default());
        assert_eq!(view.sections[0].key, "system");
        assert_eq!(view.sections[1].key, "problem");
        assert!(view.sections[1].tables[0].rows.len() == 1);
    }

    #[test]
    fn quiet_markdown_has_no_headings() {
        let report = Report {
            sections: vec!["system".to_string()],
            system: Some(SystemInfo::default()),
            ..Report::default()
        };
        let options = RenderOptions {
            quiet: true,
            ..RenderOptions::default()
        };
        let view = build(&report, &options);
        let markdown = crate::render::markdown::render(&view);
        assert!(!markdown.contains("# my-info"));
        assert!(!markdown.contains("## "));
    }

    #[test]
    fn strips_terminal_control_characters() {
        let report = Report {
            sections: vec!["system".to_string()],
            system: Some(SystemInfo {
                name: Some("\u{1b}[31mEVIL\u{1b}[0m".to_string()),
                ..SystemInfo::default()
            }),
            ..Report::default()
        };
        let view = build(&report, &RenderOptions::default());
        let value = &view.sections[0].fields[0].1;
        assert!(!value.contains('\u{1b}'), "{value:?}");
        assert!(value.contains("EVIL"));
    }

    #[test]
    fn filters_device_rows() {
        // The full filtering path is covered through RenderOptions in the CLI
        // integration tests; the helper itself is trivial.
        assert!(util::contains_ignore_case(
            "Ethernet Controller",
            "ethernet"
        ));
    }

    #[test]
    fn health_fields_exist() {
        let report = Report {
            sections: vec!["health".to_string()],
            health: Some(Health {
                status: "ok".to_string(),
                ..Health::default()
            }),
            ..Report::default()
        };
        let view = build(&report, &RenderOptions::default());
        assert_eq!(view.sections[0].fields[0].1, "ok");
    }
}
