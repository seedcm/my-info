//! Numbered, bilingual menu tree for `mi 01` / `mi english`.
//!
//! 中文：编号菜单；01-20 为大类，0101-… 为子项。每个节点映射到已有
//! Report 信息域及字段/表格/列/行选择器，不复制采集逻辑。

use crate::sections::Sections;

/// One menu node. Codes are two digits for a top-level group and four for a
/// child (for example `01` and `0101`).
#[derive(Debug, Clone, Copy)]
pub struct MenuNode {
    pub code: &'static str,
    pub level: u8,
    pub section: Sections,
    pub zh: &'static str,
    pub en: &'static str,
    pub aliases: &'static [&'static str],
    pub all_section: bool,
    pub fields: &'static [&'static str],
    pub tables: &'static [&'static str],
    pub columns: &'static [&'static str],
    pub rows: &'static [(&'static str, &'static str)],
}

macro_rules! full {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*]) => {
        MenuNode {
            code: $code, level: 1, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: true,
            fields: &[], tables: &[], columns: &[], rows: &[],
        }
    };
}
macro_rules! fields {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], [$($field:literal),*]) => {
        MenuNode {
            code: $code, level: 2, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[$($field),*], tables: &[], columns: &[], rows: &[],
        }
    };
}
macro_rules! top_fields {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], [$($field:literal),*]) => {
        MenuNode {
            code: $code, level: 1, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[$($field),*], tables: &[], columns: &[], rows: &[],
        }
    };
}
macro_rules! top_table {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], $table:literal) => {
        MenuNode {
            code: $code, level: 1, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[], tables: &[$table], columns: &[], rows: &[],
        }
    };
}
macro_rules! table {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], $table:literal) => {
        MenuNode {
            code: $code, level: 2, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[], tables: &[$table], columns: &[], rows: &[],
        }
    };
}
macro_rules! columns {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], [$($column:literal),*]) => {
        MenuNode {
            code: $code, level: 2, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[], tables: &[""], columns: &[$($column),*], rows: &[],
        }
    };
}
macro_rules! columns_in {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], $table:literal, [$($column:literal),*]) => {
        MenuNode {
            code: $code, level: 2, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[], tables: &[$table], columns: &[$($column),*], rows: &[],
        }
    };
}
macro_rules! rows {
    ($code:literal, $sec:ident, $zh:literal, $en:literal, [$($alias:literal),*], $table:literal, $col:literal, $val:literal) => {
        MenuNode {
            code: $code, level: 2, section: Sections::$sec, zh: $zh, en: $en,
            aliases: &[$($alias),*], all_section: false,
            fields: &[], tables: &[$table], columns: &[], rows: &[($col, $val)],
        }
    };
}

pub static NODES: &[MenuNode] = &[
    // 01 System
    full!("01", SYSTEM, "系统", "System", ["system", "sys", "系统"]),
    fields!(
        "0101",
        SYSTEM,
        "主机名",
        "Hostname",
        ["hostname", "host", "主机名"],
        ["Hostname"]
    ),
    fields!(
        "0102",
        SYSTEM,
        "操作系统",
        "Operating system",
        ["os", "操作系统"],
        ["OS"]
    ),
    fields!(
        "0103",
        SYSTEM,
        "系统版本",
        "System version",
        ["version", "系统版本", "版本"],
        ["Version"]
    ),
    fields!(
        "0104",
        SYSTEM,
        "内核",
        "Kernel",
        ["kernel", "内核"],
        ["Kernel"]
    ),
    fields!(
        "0105",
        SYSTEM,
        "架构",
        "Architecture",
        ["architecture", "arch", "架构"],
        ["Architecture"]
    ),
    fields!(
        "0106",
        SYSTEM,
        "运行时间",
        "Uptime",
        ["uptime", "运行时间"],
        ["Uptime"]
    ),
    fields!(
        "0107",
        SYSTEM,
        "启动时间",
        "Boot time",
        ["boot", "boottime", "启动时间"],
        ["Boot time"]
    ),
    fields!(
        "0108",
        SYSTEM,
        "固件",
        "Firmware",
        ["firmware", "bios", "固件"],
        ["Firmware"]
    ),
    fields!(
        "0109",
        SYSTEM,
        "主板",
        "Board",
        ["board", "mainboard", "主板"],
        ["Board"]
    ),
    fields!(
        "0110",
        SYSTEM,
        "机箱",
        "Chassis",
        ["chassis", "机箱"],
        ["Chassis"]
    ),
    fields!(
        "0111",
        SYSTEM,
        "时区",
        "Time zone",
        ["timezone", "时区"],
        ["Timezone"]
    ),
    fields!(
        "0112",
        SYSTEM,
        "虚拟化",
        "Virtualization",
        ["virtualization", "virt", "虚拟化"],
        ["Virtualization"]
    ),
    // 02 Processor
    top_fields!(
        "02",
        CPU,
        "处理器",
        "Processor",
        ["cpu", "processor", "处理器"],
        [
            "Model",
            "Vendor",
            "Architecture",
            "Cores",
            "Sockets",
            "Max frequency",
            "Usage",
            "Load average",
            "Caches",
            "Features",
            "Microcode"
        ]
    ),
    fields!("0201", CPU, "型号", "Model", ["model", "型号"], ["Model"]),
    fields!(
        "0202",
        CPU,
        "厂商",
        "Vendor",
        ["vendor", "manufacturer", "厂商"],
        ["Vendor"]
    ),
    fields!(
        "0203",
        CPU,
        "架构",
        "Architecture",
        ["architecture", "arch", "架构"],
        ["Architecture"]
    ),
    fields!("0204", CPU, "核心", "Cores", ["cores", "核心"], ["Cores"]),
    fields!(
        "0205",
        CPU,
        "插槽",
        "Sockets",
        ["sockets", "插槽"],
        ["Sockets"]
    ),
    fields!(
        "0206",
        CPU,
        "最大频率",
        "Max frequency",
        ["frequency", "freq", "最大频率", "频率"],
        ["Max frequency"]
    ),
    fields!(
        "0207",
        CPU,
        "使用率",
        "Usage",
        ["usage", "使用率"],
        ["Usage"]
    ),
    fields!(
        "0208",
        CPU,
        "平均负载",
        "Load average",
        ["load", "loadaverage", "负载"],
        ["Load average"]
    ),
    fields!(
        "0209",
        CPU,
        "缓存",
        "Caches",
        ["cache", "caches", "缓存"],
        ["Caches"]
    ),
    fields!(
        "0210",
        CPU,
        "特性",
        "Features",
        ["features", "flags", "特性"],
        ["Features"]
    ),
    fields!(
        "0211",
        CPU,
        "微码",
        "Microcode",
        ["microcode", "微码"],
        ["Microcode"]
    ),
    columns!(
        "0212",
        CPU,
        "实时频率",
        "Current frequencies",
        ["mhz", "current", "实时频率"],
        ["Core", "MHz"]
    ),
    // 03 Logical processors
    top_table!(
        "03",
        CPU,
        "逻辑处理器",
        "Logical processors",
        ["logical", "logicalprocessors", "逻辑处理器", "核心表"],
        "Logical processors"
    ),
    // 04 Memory
    top_fields!(
        "04",
        MEMORY,
        "内存",
        "Memory",
        ["memory", "mem", "ram", "内存"],
        [
            "Total",
            "Used",
            "Available",
            "Usage",
            "Cached",
            "Buffers",
            "Swap"
        ]
    ),
    fields!(
        "0401",
        MEMORY,
        "总量",
        "Total",
        ["total", "总量"],
        ["Total"]
    ),
    fields!("0402", MEMORY, "已用", "Used", ["used", "已用"], ["Used"]),
    fields!(
        "0403",
        MEMORY,
        "可用",
        "Available",
        ["available", "可用"],
        ["Available"]
    ),
    fields!(
        "0404",
        MEMORY,
        "使用率",
        "Usage",
        ["usage", "使用率"],
        ["Usage"]
    ),
    fields!(
        "0405",
        MEMORY,
        "缓存",
        "Cached",
        ["cached", "cache", "缓存"],
        ["Cached"]
    ),
    fields!(
        "0406",
        MEMORY,
        "缓冲",
        "Buffers",
        ["buffers", "缓冲"],
        ["Buffers"]
    ),
    fields!(
        "0407",
        MEMORY,
        "交换空间",
        "Swap",
        ["swap", "交换"],
        ["Swap"]
    ),
    table!(
        "0408",
        MEMORY,
        "内存条",
        "Memory modules",
        ["modules", "dimm", "内存条"],
        "Modules"
    ),
    // 05 NUMA
    top_table!(
        "05",
        MEMORY,
        "NUMA 节点",
        "NUMA nodes",
        ["numa", "nodes", "numa节点"],
        "NUMA nodes"
    ),
    // 06 GPU
    full!("06", GPU, "显卡", "GPU", ["gpu", "graphics", "显卡"]),
    table!(
        "0601",
        GPU,
        "显卡列表",
        "GPU list",
        ["gpus", "list", "显卡列表"],
        ""
    ),
    columns!(
        "0602",
        GPU,
        "驱动",
        "Driver",
        ["driver", "驱动"],
        ["Model", "Vendor", "Driver", "Version", "Status"]
    ),
    columns!(
        "0603",
        GPU,
        "显存",
        "VRAM",
        ["vram", "显存"],
        ["Model", "VRAM"]
    ),
    columns!(
        "0604",
        GPU,
        "温度",
        "Temperature",
        ["temperature", "temp", "温度"],
        ["Model", "Temp"]
    ),
    columns!(
        "0605",
        GPU,
        "利用率",
        "Utilization",
        ["util", "utilization", "利用率"],
        ["Model", "Util"]
    ),
    columns!(
        "0606",
        GPU,
        "分辨率",
        "Resolution",
        ["resolution", "分辨率"],
        ["Model", "Resolution"]
    ),
    // 07 Disk
    top_table!(
        "07",
        DISK,
        "磁盘",
        "Disk",
        ["disk", "disks", "storage", "磁盘"],
        ""
    ),
    table!(
        "0701",
        DISK,
        "磁盘列表",
        "Disk list",
        ["disks", "list", "磁盘列表"],
        ""
    ),
    columns!(
        "0702",
        DISK,
        "磁盘健康",
        "Disk health",
        ["health", "smart", "健康"],
        ["Disk", "Health"]
    ),
    table!(
        "0703",
        DISK,
        "磁盘挂载点",
        "Disk mount points",
        ["diskmounts", "磁盘挂载"],
        "Mounts"
    ),
    // 08 Mount points
    top_table!(
        "08",
        DISK,
        "挂载点",
        "Mount points",
        ["mounts", "mountpoints", "挂载点"],
        "Mounts"
    ),
    columns_in!(
        "0801",
        DISK,
        "空间用量",
        "Space usage",
        ["space", "usage", "用量"],
        "Mounts",
        ["Disk", "Mount", "FS", "Free", "Used"]
    ),
    // 09 Network
    top_table!(
        "09",
        NETWORK,
        "网络",
        "Network",
        ["network", "net", "网络"],
        ""
    ),
    columns!(
        "0901",
        NETWORK,
        "地址",
        "Addresses",
        ["address", "addr", "ip", "地址"],
        ["Interface", "IPv4", "IPv6", "MAC"]
    ),
    columns!(
        "0902",
        NETWORK,
        "状态与类型",
        "State and type",
        ["state", "type", "状态", "类型"],
        ["Interface", "State", "Type"]
    ),
    columns!(
        "0903",
        NETWORK,
        "速率与 MTU",
        "Speed and MTU",
        ["speed", "duplex", "mtu", "速率"],
        ["Interface", "Speed", "Duplex", "MTU"]
    ),
    columns!(
        "0904",
        NETWORK,
        "流量",
        "Traffic",
        ["traffic", "rx", "tx", "流量"],
        ["Interface", "RX", "TX"]
    ),
    columns!(
        "0905",
        NETWORK,
        "网关",
        "Gateways",
        ["gateway", "网关"],
        ["Interface", "Gateway"]
    ),
    columns!(
        "0906",
        NETWORK,
        "驱动",
        "Driver",
        ["driver", "驱动"],
        ["Interface", "Driver"]
    ),
    // 10 Wireless
    top_table!(
        "10",
        NETWORK,
        "无线",
        "Wireless",
        ["wireless", "wifi", "无线"],
        "Wireless"
    ),
    // 11 Display
    full!(
        "11",
        DISPLAY,
        "显示",
        "Display",
        ["display", "displays", "显示"]
    ),
    columns!(
        "1101",
        DISPLAY,
        "状态与型号",
        "Status and model",
        ["status", "model", "状态", "型号"],
        ["Connector", "Status", "Vendor", "Model"]
    ),
    columns!(
        "1102",
        DISPLAY,
        "分辨率",
        "Resolution",
        ["resolution", "分辨率"],
        ["Connector", "Resolution"]
    ),
    columns!(
        "1103",
        DISPLAY,
        "刷新率",
        "Refresh rate",
        ["refresh", "fps", "hz", "刷新率"],
        ["Connector", "Refresh"]
    ),
    // 12 Sensors
    full!(
        "12",
        SENSOR,
        "传感器",
        "Sensors",
        ["sensor", "sensors", "传感器"]
    ),
    rows!(
        "1201",
        SENSOR,
        "温度",
        "Temperature",
        ["temperature", "temp", "温度"],
        "",
        "Kind",
        "temperature"
    ),
    rows!(
        "1202",
        SENSOR,
        "风扇",
        "Fans",
        ["fan", "fans", "风扇"],
        "",
        "Kind",
        "fan"
    ),
    rows!(
        "1203",
        SENSOR,
        "电压",
        "Voltage",
        ["voltage", "volt", "电压"],
        "",
        "Kind",
        "voltage"
    ),
    rows!(
        "1204",
        SENSOR,
        "功率",
        "Power",
        ["power", "功率"],
        "",
        "Kind",
        "power"
    ),
    rows!(
        "1205",
        SENSOR,
        "电流",
        "Current",
        ["current", "电流"],
        "",
        "Kind",
        "current"
    ),
    // 13 Battery
    full!("13", BATTERY, "电池", "Battery", ["battery", "bat", "电池"]),
    columns!(
        "1301",
        BATTERY,
        "状态",
        "Status",
        ["status", "状态"],
        ["Battery", "Status"]
    ),
    columns!(
        "1302",
        BATTERY,
        "电量",
        "Charge",
        ["charge", "capacity", "电量"],
        ["Battery", "Charge"]
    ),
    columns!(
        "1303",
        BATTERY,
        "健康度",
        "Health",
        ["health", "健康"],
        ["Battery", "Health"]
    ),
    columns!(
        "1304",
        BATTERY,
        "功率与剩余",
        "Power and remaining",
        ["power", "remaining", "功率", "剩余"],
        ["Battery", "Power", "Remaining"]
    ),
    // 14 Devices
    full!(
        "14",
        DEVICE,
        "设备",
        "Devices",
        ["device", "devices", "dev", "设备"]
    ),
    rows!(
        "1401",
        DEVICE,
        "PCI 设备",
        "PCI devices",
        ["pci", "PCI"],
        "",
        "Bus",
        "pci"
    ),
    rows!(
        "1402",
        DEVICE,
        "USB 设备",
        "USB devices",
        ["usb", "USB"],
        "",
        "Bus",
        "usb"
    ),
    rows!(
        "1403",
        DEVICE,
        "平台设备",
        "Platform devices",
        ["platform", "平台"],
        "",
        "Bus",
        "platform"
    ),
    rows!(
        "1404",
        DEVICE,
        "ACPI 设备",
        "ACPI devices",
        ["acpi", "ACPI"],
        "",
        "Bus",
        "acpi"
    ),
    rows!(
        "1405",
        DEVICE,
        "异常设备",
        "Problem devices",
        ["error", "errors", "异常"],
        "",
        "Status",
        "error"
    ),
    // 15 Drivers
    full!(
        "15",
        DRIVER,
        "驱动",
        "Drivers",
        ["driver", "drivers", "drv", "驱动"]
    ),
    rows!(
        "1501",
        DRIVER,
        "已加载",
        "Loaded",
        ["loaded", "已加载"],
        "",
        "Loaded",
        "yes"
    ),
    rows!(
        "1502",
        DRIVER,
        "内核模块",
        "Kernel modules",
        ["module", "modules", "模块"],
        "",
        "Kind",
        "module"
    ),
    table!(
        "1503",
        DRIVER,
        "驱动绑定",
        "Binding",
        ["bound", "bind", "绑定"],
        ""
    ),
    // 16 Applications and processes
    top_table!(
        "16",
        APP,
        "应用与进程",
        "Applications and processes",
        ["app", "apps", "process", "processes", "应用", "进程"],
        "Processes"
    ),
    table!(
        "1601",
        APP,
        "进程列表",
        "Process list",
        ["processlist", "ps", "进程列表"],
        "Processes"
    ),
    columns_in!(
        "1602",
        APP,
        "进程 CPU",
        "Process CPU",
        ["processcpu", "cpu", "进程CPU"],
        "Processes",
        ["PID", "Process", "CPU"]
    ),
    columns_in!(
        "1603",
        APP,
        "进程内存",
        "Process memory",
        ["processmemory", "memory", "进程内存"],
        "Processes",
        ["PID", "Process", "Memory"]
    ),
    columns_in!(
        "1604",
        APP,
        "PID",
        "PID",
        ["pid"],
        "Processes",
        ["PID", "Process"]
    ),
    // 17 Windows
    top_table!(
        "17",
        APP,
        "窗口",
        "Windows",
        ["window", "windows", "窗口"],
        "Windows"
    ),
    columns_in!(
        "1701",
        APP,
        "窗口列表",
        "Window list",
        ["windowlist", "窗口列表"],
        "Windows",
        ["ID", "Application", "Title", "PID"]
    ),
    columns_in!(
        "1702",
        APP,
        "窗口标题",
        "Window titles",
        ["title", "titles", "标题"],
        "Windows",
        ["ID", "Application", "Title"]
    ),
    columns_in!(
        "1703",
        APP,
        "窗口位置",
        "Window geometry",
        ["geometry", "位置"],
        "Windows",
        ["ID", "Title", "Workspace", "Monitor", "Geometry"]
    ),
    // 18 Problems
    full!(
        "18",
        PROBLEM,
        "问题",
        "Problems",
        ["problem", "problems", "prob", "issue", "问题"]
    ),
    table!(
        "1801",
        PROBLEM,
        "全部问题",
        "All problems",
        ["allproblems", "全部问题"],
        ""
    ),
    rows!(
        "1802",
        PROBLEM,
        "严重问题",
        "Critical",
        ["critical", "严重"],
        "",
        "Severity",
        "critical"
    ),
    rows!(
        "1803",
        PROBLEM,
        "警告",
        "Warnings",
        ["warning", "warnings", "警告"],
        "",
        "Severity",
        "warning"
    ),
    rows!(
        "1804",
        PROBLEM,
        "提示",
        "Information",
        ["info", "information", "提示"],
        "",
        "Severity",
        "info"
    ),
    table!(
        "1805",
        PROBLEM,
        "排查方法",
        "Inspection",
        ["inspect", "howto", "排查"],
        "Inspect"
    ),
    // 19 Health
    full!("19", HEALTH, "健康", "Health", ["health", "hlt", "健康"]),
    fields!(
        "1901",
        HEALTH,
        "总体状态",
        "Overall status",
        ["status", "overall", "状态"],
        ["Status", "Critical", "Warnings"]
    ),
    table!(
        "1902",
        HEALTH,
        "检查项",
        "Checks",
        ["checks", "检查"],
        "Checks"
    ),
    // 20 All
    full!("20", ALL, "全部", "All", ["all", "everything", "全部"]),
];

/// All top-level nodes (01, 02, ...).
pub fn top_level() -> impl Iterator<Item = &'static MenuNode> {
    NODES.iter().filter(|node| node.level == 1)
}

/// Children of a two-digit top-level code.
pub fn children(code: &str) -> impl Iterator<Item = &'static MenuNode> {
    let prefix = if code.len() == 2 {
        Some(code.to_string())
    } else {
        None
    };
    NODES.iter().filter(move |node| {
        node.level == 2
            && prefix
                .as_deref()
                .is_some_and(|prefix| node.code.starts_with(prefix))
    })
}

/// Find by exact code.
pub fn find_code(code: &str) -> Option<&'static MenuNode> {
    NODES.iter().find(|node| node.code == code)
}

fn matches_name(node: &MenuNode, name: &str) -> bool {
    let name = name.trim();
    node.en.eq_ignore_ascii_case(name)
        || node.zh == name
        || node
            .aliases
            .iter()
            .any(|alias| alias.eq_ignore_ascii_case(name) || *alias == name)
}

/// Resolve a name (English/Chinese/alias). Returns all matches so callers can
/// report ambiguity instead of guessing.
pub fn matches_name_nodes(name: &str) -> Vec<&'static MenuNode> {
    NODES
        .iter()
        .filter(|node| matches_name(node, name))
        .collect()
}

/// Resolve a code or a unique name.
pub fn resolve(raw: &str) -> Result<&'static MenuNode, String> {
    let raw = raw.trim();
    if let Some(node) = find_code(raw) {
        return Ok(node);
    }
    let matches = matches_name_nodes(raw);
    match matches.as_slice() {
        [] => Err(format!("unknown menu item '{raw}'")),
        [node] => Ok(node),
        many => Err(format!(
            "ambiguous menu name '{raw}'; use a code: {}",
            many.iter()
                .map(|node| node.code)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// True when a token is a 2- or 4-digit code.
pub fn is_code(raw: &str) -> bool {
    (raw.len() == 2 || raw.len() == 4) && raw.chars().all(|ch| ch.is_ascii_digit())
}

/// Convenience for callers that only want to know whether a name exists.
pub fn is_name(raw: &str) -> bool {
    !matches_name_nodes(raw).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_codes_and_unique_names() {
        assert_eq!(resolve("01").unwrap().en, "System");
        assert_eq!(resolve("0101").unwrap().en, "Hostname");
        assert_eq!(resolve("hostname").unwrap().code, "0101");
        assert_eq!(resolve("windows").unwrap().code, "17");
    }

    #[test]
    fn reports_ambiguous_names() {
        let error = resolve("model").unwrap_err();
        assert!(error.contains("ambiguous"));
        assert!(error.contains("0201"));
    }

    #[test]
    fn every_top_has_children_except_groups() {
        for node in top_level() {
            if ["03", "05", "08", "10", "16", "17", "19", "20"].contains(&node.code) {
                continue;
            }
            assert!(children(node.code).next().is_some(), "{}", node.code);
        }
    }
}
