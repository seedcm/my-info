//! Section sub-items (子项) used for focused output.
//! 中文：每个信息域的子项注册表，提供中英名称、字段/表格/列/行选择器。
//!
//! Each item describes which rendered fields, tables, columns or rows belong
//! to it.  The renderer applies the selection after a full section has been
//! built, so every item composes with formats, filters and live refresh.

use crate::sections::Sections;

/// One selectable sub-item of a section.
#[derive(Debug, Clone, Copy)]
pub struct ItemSpec {
    pub section: Sections,
    pub key: &'static str,
    /// Chinese display name.
    pub zh: &'static str,
    /// English display name.
    pub en: &'static str,
    pub aliases: &'static [&'static str],
    /// Rendered field labels to keep.
    pub fields: &'static [&'static str],
    /// Table titles to keep ("" means the main table).
    pub tables: &'static [&'static str],
    /// Table columns to keep. Empty means all columns.
    pub columns: &'static [&'static str],
    /// (column, value) row filters; rows matching any filter are kept.
    pub rows: &'static [(&'static str, &'static str)],
}
use Sections as S;

macro_rules! item {
    ($sec:ident, $key:literal, $zh:literal, $en:literal, [$($alias:literal),*], [$($field:literal),*], [$($table:literal),*], [$($column:literal),*], [$($rc:literal => $rv:literal),*]) => {
        ItemSpec {
            section: S::$sec,
            key: $key,
            zh: $zh,
            en: $en,
            aliases: &[$($alias),*],
            fields: &[$($field),*],
            tables: &[$($table),*],
            columns: &[$($column),*],
            rows: &[$(($rc, $rv)),*],
        }
    };
}

pub static ITEMS: &[ItemSpec] = &[
    // system
    item!(
        SYSTEM,
        "host",
        "主机与系统",
        "Host and OS",
        ["hostname", "os", "system", "主机", "系统"],
        ["Hostname", "OS", "Version", "Kernel", "Architecture"],
        [],
        [],
        []
    ),
    item!(
        SYSTEM,
        "uptime",
        "运行时间",
        "Uptime",
        ["boot", "time", "运行时间", "启动"],
        ["Uptime", "Boot time"],
        [],
        [],
        []
    ),
    item!(
        SYSTEM,
        "firmware",
        "固件",
        "Firmware",
        ["bios", "uefi", "固件"],
        ["Firmware"],
        [],
        [],
        []
    ),
    item!(
        SYSTEM,
        "board",
        "主板与机箱",
        "Board and chassis",
        ["mainboard", "chassis", "主板", "机箱"],
        ["Board", "Chassis"],
        [],
        [],
        []
    ),
    item!(
        SYSTEM,
        "clock",
        "时区与虚拟化",
        "Time zone and virtualization",
        ["timezone", "virt", "时区", "虚拟化"],
        ["Timezone", "Virtualization"],
        [],
        [],
        []
    ),
    // cpu
    item!(
        CPU,
        "model",
        "型号与厂商",
        "Model and vendor",
        ["vendor", "型号", "厂商"],
        ["Model", "Vendor", "Architecture"],
        [],
        [],
        []
    ),
    item!(
        CPU,
        "cores",
        "核心与拓扑",
        "Cores and topology",
        ["core", "topology", "核心", "拓扑"],
        ["Cores", "Sockets"],
        ["Logical processors"],
        [],
        []
    ),
    item!(
        CPU,
        "freq",
        "频率",
        "Frequency",
        ["mhz", "clock", "频率", "主频"],
        ["Max frequency"],
        [],
        [],
        []
    ),
    item!(
        CPU,
        "usage",
        "利用率与负载",
        "Usage and load",
        ["load", "util", "使用率", "负载"],
        ["Usage", "Load average"],
        [],
        [],
        []
    ),
    item!(
        CPU,
        "cache",
        "缓存",
        "Caches",
        ["caches", "缓存"],
        ["Caches"],
        [],
        [],
        []
    ),
    item!(
        CPU,
        "features",
        "特性与微码",
        "Features and microcode",
        ["flags", "microcode", "特性", "微码"],
        ["Features", "Microcode"],
        [],
        [],
        []
    ),
    // memory
    item!(
        MEMORY,
        "usage",
        "内存用量",
        "Memory usage",
        ["mem", "used", "内存", "用量"],
        ["Total", "Used", "Available", "Usage", "Cached", "Buffers"],
        [],
        [],
        []
    ),
    item!(
        MEMORY,
        "swap",
        "交换空间",
        "Swap",
        ["交换", "虚拟内存"],
        ["Swap"],
        [],
        [],
        []
    ),
    item!(
        MEMORY,
        "modules",
        "内存条",
        "Memory modules",
        ["dimm", "内存条", "内存模块"],
        [],
        ["Modules"],
        [],
        []
    ),
    item!(
        MEMORY,
        "numa",
        "NUMA 节点",
        "NUMA nodes",
        ["node", "节点"],
        [],
        ["NUMA nodes"],
        [],
        []
    ),
    // gpu
    item!(
        GPU,
        "list",
        "显卡列表",
        "GPU list",
        ["all", "显卡", "列表"],
        [],
        [""],
        [],
        []
    ),
    item!(
        GPU,
        "driver",
        "驱动",
        "Driver",
        ["drivers", "驱动"],
        [],
        [""],
        ["Model", "Vendor", "Driver", "Version", "Status"],
        []
    ),
    item!(
        GPU,
        "memory",
        "显存",
        "VRAM",
        ["vram", "显存"],
        [],
        [""],
        ["Model", "VRAM"],
        []
    ),
    item!(
        GPU,
        "temp",
        "温度",
        "Temperature",
        ["temperature", "温度"],
        [],
        [""],
        ["Model", "Temp"],
        []
    ),
    item!(
        GPU,
        "util",
        "利用率",
        "Utilization",
        ["utilization", "使用率"],
        [],
        [""],
        ["Model", "Util"],
        []
    ),
    item!(
        GPU,
        "resolution",
        "分辨率",
        "Resolution",
        ["display", "分辨率"],
        [],
        [""],
        ["Model", "Resolution"],
        []
    ),
    // disk
    item!(
        DISK,
        "list",
        "磁盘列表",
        "Disk list",
        ["disks", "磁盘", "列表"],
        [],
        [""],
        [],
        []
    ),
    item!(
        DISK,
        "mounts",
        "挂载点",
        "Mount points",
        ["mount", "挂载", "分区"],
        [],
        ["Mounts"],
        [],
        []
    ),
    item!(
        DISK,
        "usage",
        "空间用量",
        "Space usage",
        ["free", "用量", "空间"],
        [],
        ["Mounts"],
        ["Disk", "Mount", "FS", "Free", "Used"],
        []
    ),
    item!(
        DISK,
        "health",
        "健康",
        "Health",
        ["smart", "健康"],
        [],
        [""],
        ["Disk", "Health"],
        []
    ),
    // network
    item!(
        NETWORK,
        "addr",
        "地址",
        "Addresses",
        ["address", "ip", "地址"],
        [],
        [""],
        ["Interface", "IPv4", "IPv6", "MAC"],
        []
    ),
    item!(
        NETWORK,
        "state",
        "状态与类型",
        "State and type",
        ["status", "状态", "类型"],
        [],
        [""],
        ["Interface", "State", "Type"],
        []
    ),
    item!(
        NETWORK,
        "traffic",
        "流量",
        "Traffic",
        ["rx", "tx", "流量"],
        [],
        [""],
        ["Interface", "RX", "TX"],
        []
    ),
    item!(
        NETWORK,
        "speed",
        "速率",
        "Speed",
        ["速率", "带宽"],
        [],
        [""],
        ["Interface", "Speed"],
        []
    ),
    item!(
        NETWORK,
        "wifi",
        "无线信号",
        "Wireless",
        ["wireless", "无线", "信号"],
        [],
        ["Wireless"],
        [],
        []
    ),
    // display
    item!(
        DISPLAY,
        "list",
        "显示接口",
        "Connectors",
        ["connector", "接口", "列表"],
        [],
        [""],
        [],
        []
    ),
    item!(
        DISPLAY,
        "resolution",
        "分辨率",
        "Resolution",
        ["分辨率"],
        [],
        [""],
        ["Connector", "Resolution"],
        []
    ),
    item!(
        DISPLAY,
        "refresh",
        "刷新率 / FPS",
        "Refresh rate / FPS",
        ["fps", "hz", "刷新率", "帧率"],
        [],
        [""],
        ["Connector", "Refresh"],
        []
    ),
    item!(
        DISPLAY,
        "status",
        "状态",
        "Status",
        ["状态"],
        [],
        [""],
        ["Connector", "Status", "Vendor", "Model"],
        []
    ),
    // sensor
    item!(SENSOR, "temp", "温度", "Temperature", ["temperature", "温度"], [], [""], [], ["Kind" => "temperature"]),
    item!(SENSOR, "fan", "风扇", "Fans", ["fans", "风扇", "转速"], [], [""], [], ["Kind" => "fan"]),
    item!(SENSOR, "voltage", "电压", "Voltage", ["volt", "电压"], [], [""], [], ["Kind" => "voltage"]),
    item!(SENSOR, "power", "功率", "Power", ["功率", "功耗"], [], [""], [], ["Kind" => "power"]),
    item!(SENSOR, "current", "电流", "Current", ["电流"], [], [""], [], ["Kind" => "current"]),
    // battery
    item!(
        BATTERY,
        "status",
        "电池状态",
        "Battery status",
        ["状态", "交流"],
        [],
        [""],
        ["Battery", "Status"],
        []
    ),
    item!(
        BATTERY,
        "charge",
        "电量",
        "Charge",
        ["capacity", "电量", "容量"],
        [],
        [""],
        ["Battery", "Charge"],
        []
    ),
    item!(
        BATTERY,
        "health",
        "健康度",
        "Health",
        ["健康", "损耗"],
        [],
        [""],
        ["Battery", "Health"],
        []
    ),
    item!(
        BATTERY,
        "power",
        "功率与剩余",
        "Power and remaining",
        ["功率", "剩余"],
        [],
        [""],
        ["Battery", "Power", "Remaining"],
        []
    ),
    // device
    item!(DEVICE, "pci", "PCI 设备", "PCI devices", ["pci", "PCI"], [], [""], [], ["Bus" => "pci"]),
    item!(DEVICE, "usb", "USB 设备", "USB devices", ["usb", "USB"], [], [""], [], ["Bus" => "usb"]),
    item!(DEVICE, "platform", "平台设备", "Platform devices", ["platform", "平台"], [], [""], [], ["Bus" => "platform"]),
    item!(DEVICE, "acpi", "ACPI 设备", "ACPI devices", ["acpi", "ACPI"], [], [""], [], ["Bus" => "acpi"]),
    item!(DEVICE, "errors", "异常设备", "Problem devices", ["error", "unbound", "异常", "未绑定"], [], [""], [], ["Status" => "error", "Status" => "unbound", "Status" => "unknown"]),
    // driver
    item!(DRIVER, "loaded", "已加载驱动", "Loaded drivers", ["loaded", "已加载"], [], [""], [], ["Loaded" => "yes"]),
    item!(DRIVER, "module", "内核模块", "Kernel modules", ["modules", "模块"], [], [""], [], ["Kind" => "module"]),
    item!(
        DRIVER,
        "bound",
        "已绑定驱动",
        "Bound drivers",
        ["bound", "devices", "已绑定"],
        [],
        [""],
        ["Driver", "Kind", "Devices", "Loaded"],
        []
    ),
    // problem
    item!(PROBLEM, "critical", "严重问题", "Critical problems", ["严重", "critical"], [], [""], [], ["Severity" => "critical"]),
    item!(PROBLEM, "warning", "警告", "Warnings", ["警告", "warning"], [], [""], [], ["Severity" => "warning"]),
    item!(PROBLEM, "info", "提示", "Information", ["信息", "info"], [], [""], [], ["Severity" => "info"]),
    item!(
        PROBLEM,
        "detail",
        "详情",
        "Details",
        ["详情", "detail"],
        [],
        [""],
        [],
        []
    ),
    item!(
        PROBLEM,
        "inspect",
        "排查方法",
        "Inspection steps",
        ["how", "fix", "排查", "诊断"],
        [],
        ["Inspect"],
        [],
        []
    ),
    // health
    item!(
        HEALTH,
        "status",
        "总体状态",
        "Overall status",
        ["状态", "status"],
        ["Status", "Critical", "Warnings"],
        [],
        [],
        []
    ),
    item!(
        HEALTH,
        "checks",
        "检查项",
        "Checks",
        ["检查", "checks"],
        [],
        ["Checks"],
        [],
        []
    ),
    // app
    item!(
        APP,
        "process",
        "进程",
        "Processes",
        ["processes", "ps", "进程"],
        [],
        ["Processes"],
        [],
        []
    ),
    item!(
        APP,
        "window",
        "窗口",
        "Windows",
        ["windows", "win", "窗口"],
        [],
        ["Windows"],
        [],
        []
    ),
    item!(
        APP,
        "cpu",
        "进程 CPU",
        "Process CPU",
        ["usage", "使用率", "占用"],
        [],
        ["Processes"],
        ["PID", "Process", "CPU"],
        []
    ),
    item!(
        APP,
        "memory",
        "进程内存",
        "Process memory",
        ["mem", "内存"],
        [],
        ["Processes"],
        ["PID", "Process", "Memory"],
        []
    ),
    item!(
        APP,
        "pid",
        "PID",
        "PID",
        ["pid"],
        [],
        ["Processes"],
        ["PID", "Process"],
        []
    ),
];

/// All items for one section.
pub fn for_section(section: Sections) -> impl Iterator<Item = &'static ItemSpec> {
    ITEMS.iter().filter(move |item| item.section == section)
}

/// Qualified stable key, e.g. `cpu.usage`.
pub fn qualified(item: &ItemSpec) -> String {
    format!("{}.{}", item.section.name(), item.key)
}

fn matches_name(item: &ItemSpec, raw: &str) -> bool {
    let raw = raw.trim();
    if raw.eq_ignore_ascii_case(item.key) || raw.eq_ignore_ascii_case(&qualified(item)) {
        return true;
    }
    if item.zh == raw || item.en.eq_ignore_ascii_case(raw) {
        return true;
    }
    item.aliases
        .iter()
        .any(|alias| alias.eq_ignore_ascii_case(raw) || *alias == raw)
}

/// True when a token names an item (unqualified or qualified).
pub fn known(raw: &str) -> bool {
    if raw.trim().eq_ignore_ascii_case("all") {
        return true;
    }
    ITEMS.iter().any(|item| matches_name(item, raw))
}

/// Resolve an unqualified or `section.item` key in the requested sections.
pub fn resolve(raw: &str, sections: Sections) -> Result<&'static ItemSpec, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty item".to_string());
    }
    let candidates: Vec<&'static ItemSpec> =
        if let Some((section_name, key)) = trimmed.split_once('.') {
            let section = Sections::from_name(section_name)
                .ok_or_else(|| format!("unknown item section '{section_name}'"))?;
            for_section(section)
                .filter(|item| matches_name(item, key))
                .collect()
        } else {
            ITEMS
                .iter()
                .filter(|item| matches_name(item, trimmed))
                .collect()
        };
    let matching: Vec<&ItemSpec> = candidates
        .into_iter()
        .filter(|item| sections.intersects(item.section))
        .collect();
    match matching.as_slice() {
        [] => Err(format!("unknown item '{raw}'")),
        [item] => Ok(item),
        many => Err(format!(
            "ambiguous item '{raw}'; use one of: {}",
            many.iter()
                .map(|item| qualified(item))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Resolve several raw keys, preserving order and dropping duplicates.
pub fn resolve_many(raw: &[String], sections: Sections) -> Result<Vec<&'static ItemSpec>, String> {
    let mut output: Vec<&'static ItemSpec> = Vec::new();
    for value in raw {
        for part in value.split(',') {
            if part.trim().is_empty() {
                continue;
            }
            let item = resolve(part, sections)?;
            if !output.iter().any(|existing| std::ptr::eq(*existing, item)) {
                output.push(item);
            }
        }
    }
    Ok(output)
}

/// All item names, useful for help and shell completion.
pub fn all_names() -> Vec<String> {
    ITEMS.iter().map(qualified).collect()
}

/// A short bilingual list for one section.
pub fn section_help(section: Sections) -> String {
    let mut output = String::new();
    for item in for_section(section) {
        output.push_str(&format!("    {:<13} {} / {}\n", item.key, item.zh, item.en));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_unique_and_qualified_items() {
        let item = resolve("usage", Sections::CPU).unwrap();
        assert_eq!(qualified(item), "cpu.usage");
        let item = resolve("cpu.freq", Sections::ALL).unwrap();
        assert_eq!(item.key, "freq");
        assert!(resolve("usage", Sections::SYSTEM).is_err());
    }

    #[test]
    fn chinese_aliases_work() {
        let item = resolve("使用率", Sections::CPU).unwrap();
        assert_eq!(qualified(item), "cpu.usage");
        let item = resolve("刷新率", Sections::DISPLAY).unwrap();
        assert_eq!(qualified(item), "display.refresh");
    }

    #[test]
    fn all_item_help_has_entries() {
        for section in Sections::ALL.iter() {
            assert!(for_section(section).next().is_some(), "{}", section.name());
        }
    }
}
