//! Human-readable diagnostics for problem codes.
//! 中文：问题代码的中英文原因、排查建议和只读命令。
//!
//! The guide is intentionally read-only. It points at standard system tools
//! and the exact `mi` command that shows the relevant section again.

/// A compact bilingual guide for one problem family.
#[derive(Debug, Clone, Copy)]
pub struct ProblemGuide {
    pub code: &'static str,
    pub title_zh: &'static str,
    pub title_en: &'static str,
    pub advice_zh: &'static str,
    pub advice_en: &'static str,
    pub commands: &'static [&'static str],
}

pub static GUIDES: &[ProblemGuide] = &[
    ProblemGuide {
        code: "pci.no_driver",
        title_zh: "PCI 设备没有绑定驱动",
        title_en: "PCI device has no bound driver",
        advice_zh: "先确认设备 ID 和内核是否识别；再检查对应驱动是否已加载或需要安装。",
        advice_en: "Confirm the device ID and kernel support, then check whether the matching driver is loaded or needs installing.",
        commands: &[
            "lspci -nnk -s <device>",
            "dmesg | grep -i '<device>'",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "usb.no_driver",
        title_zh: "USB 设备没有绑定驱动",
        title_en: "USB device has no bound driver",
        advice_zh: "查看 USB 设备树和内核日志；部分设备没有独立驱动是正常的。",
        advice_en: "Inspect the USB tree and kernel log; some devices legitimately have no separate driver.",
        commands: &[
            "lsusb -t",
            "dmesg | grep -i usb",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pci.unrecognised",
        title_zh: "PCI 设备名称未知",
        title_en: "Unknown PCI device",
        advice_zh: "更新 pci.ids 或提交设备 ID；设备本身可能仍然正常工作。",
        advice_en: "Update pci.ids or report the ID; the device may still work correctly.",
        commands: &[
            "lspci -nn -s <device>",
            "update-pciids",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "usb.unrecognised",
        title_zh: "USB 设备名称未知",
        title_en: "Unknown USB device",
        advice_zh: "核对 USB ID，更新 usb.ids；未知名称不等于设备故障。",
        advice_en: "Check the USB ID and update usb.ids; an unknown name is not necessarily a fault.",
        commands: &[
            "lsusb",
            "lsusb -t",
            "dmesg | grep -i usb",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pci.disabled",
        title_zh: "PCI 设备处于禁用状态",
        title_en: "PCI device is disabled",
        advice_zh: "检查设备是否被电源管理、BIOS 或驱动禁用；不要随意写入 enable。",
        advice_en: "Check whether firmware, power management or a driver disabled it; do not blindly write to enable.",
        commands: &[
            "lspci -vv -s <device>",
            "cat /sys/bus/pci/devices/<device>/enable",
            "dmesg | grep -i '<device>'",
        ],
    },
    ProblemGuide {
        code: "pci.aer_errors",
        title_zh: "PCIe AER 记录了错误",
        title_en: "PCIe AER errors were recorded",
        advice_zh: "区分可纠正与不可纠正错误；先检查线缆、插槽和固件，必要时更新内核/驱动。",
        advice_en: "Distinguish correctable from uncorrectable errors; check cabling, slots and firmware first.",
        commands: &[
            "lspci -vv -s <device> | grep -i -A4 aer",
            "dmesg | grep -i aer",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pci.runtime_error",
        title_zh: "PCI 设备运行时错误",
        title_en: "PCI device runtime error",
        advice_zh: "查看内核日志和驱动状态；若设备不必要，可在固件中禁用。",
        advice_en: "Inspect the kernel log and driver state; disable unnecessary devices in firmware.",
        commands: &[
            "dmesg | grep -i '<device>'",
            "lspci -vv -s <device>",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pci.link_downgraded",
        title_zh: "PCIe 链路速率/宽度降级",
        title_en: "PCIe link is downgraded",
        advice_zh: "可能是省电、插槽/线缆限制或信号问题；对比空闲与负载下的链路状态。",
        advice_en: "May be power saving, slot/cable limits or signal integrity; compare idle and loaded link state.",
        commands: &[
            "lspci -vv -s <device> | grep -i -E 'lnksta|lnkcap'",
            "dmesg | grep -i '<device>'",
        ],
    },
    ProblemGuide {
        code: "pnp.no_driver",
        title_zh: "即插即用设备没有驱动",
        title_en: "Plug-and-play device has no driver",
        advice_zh: "在设备管理器中查看硬件 ID，安装厂商驱动后重新扫描。",
        advice_en: "Check the hardware ID in Device Manager, install the vendor driver and rescan.",
        commands: &[
            "Get-PnpDevice -PresentOnly | Where-Object Status -ne 'OK'",
            "pnputil /enum-devices /problem",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pnp.unknown",
        title_zh: "即插即用设备未知",
        title_en: "Unknown plug-and-play device",
        advice_zh: "查看硬件 ID 并搜索厂商支持；未知名称不一定代表故障。",
        advice_en: "Inspect the hardware ID and vendor support; unknown does not always mean faulty.",
        commands: &[
            "Get-PnpDevice -PresentOnly | Select-Object FriendlyName,InstanceId,Status",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pnp.error",
        title_zh: "即插即用设备报告错误",
        title_en: "Plug-and-play device reports an error",
        advice_zh: "查看设备管理器错误代码；尝试重新安装驱动或更换端口。",
        advice_en: "Check the Device Manager error code; reinstall the driver or try another port.",
        commands: &[
            "Get-PnpDevice -PresentOnly | Where-Object Status -ne 'OK'",
            "pnputil /enum-devices /problem",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "pnp.disabled",
        title_zh: "即插即用设备被禁用",
        title_en: "Plug-and-play device is disabled",
        advice_zh: "确认是否有意禁用；在设备管理器或固件中启用。",
        advice_en: "Confirm it was intentionally disabled; enable it in Device Manager or firmware.",
        commands: &[
            "Get-PnpDevice -PresentOnly | Where-Object Status -eq 'Error'",
            "mi device -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "thermal.critical",
        title_zh: "温度达到临界值",
        title_en: "Temperature reached a critical level",
        advice_zh: "立即降低负载并检查散热；持续高温可能触发降频或关机。",
        advice_en: "Reduce load and check cooling immediately; sustained heat can throttle or shut down.",
        commands: &[
            "sensors",
            "cat /sys/class/thermal/thermal_zone*/temp",
            "mi sensor -f thermal -d",
        ],
    },
    ProblemGuide {
        code: "thermal.high",
        title_zh: "温度偏高",
        title_en: "Temperature is high",
        advice_zh: "检查风扇、灰尘和散热硅脂；观察负载下的变化。",
        advice_en: "Check fans, dust and thermal paste; watch the trend under load.",
        commands: &["sensors", "mi sensor -f thermal -d"],
    },
    ProblemGuide {
        code: "thermal.warm",
        title_zh: "温度偏高但仍可接受",
        title_en: "Temperature is warm but acceptable",
        advice_zh: "通常无需处理；若持续上升，再检查散热。",
        advice_en: "Usually no action needed; investigate cooling if it keeps rising.",
        commands: &["sensors", "mi sensor -d"],
    },
    ProblemGuide {
        code: "disk.full",
        title_zh: "磁盘空间已满",
        title_en: "Disk is full",
        advice_zh: "清理缓存、旧内核或大文件；先确认挂载点和使用者。",
        advice_en: "Clean caches, old kernels or large files; confirm the mount point and owner first.",
        commands: &[
            "df -h",
            "du -xhd1 <mount> | sort -h",
            "mi disk -f <mount> -d",
        ],
    },
    ProblemGuide {
        code: "disk.low_space",
        title_zh: "磁盘空间不足",
        title_en: "Disk space is low",
        advice_zh: "查找增长最快的目录并清理不需要的文件。",
        advice_en: "Find the fastest-growing directories and remove unneeded files.",
        commands: &["df -h", "du -xhd1 <mount> | sort -h", "mi disk -d"],
    },
    ProblemGuide {
        code: "disk.health",
        title_zh: "磁盘健康异常",
        title_en: "Disk health problem",
        advice_zh: "尽快备份数据；查看 SMART 属性并考虑更换磁盘。",
        advice_en: "Back up data first; inspect SMART attributes and consider replacing the disk.",
        commands: &[
            "sudo smartctl -a <device>",
            "dmesg | grep -i -E 'ata|nvme|I/O error'",
            "mi disk -d",
        ],
    },
    ProblemGuide {
        code: "battery.low",
        title_zh: "电池电量低",
        title_en: "Battery charge is low",
        advice_zh: "连接电源；如果电量持续异常下降，检查电池和充电器。",
        advice_en: "Connect power; if charge keeps dropping abnormally, check battery and charger.",
        commands: &["upower -i $(upower -e | grep BAT)", "mi battery -d"],
    },
    ProblemGuide {
        code: "battery.degraded",
        title_zh: "电池健康度下降",
        title_en: "Battery health is degraded",
        advice_zh: "核对设计容量与循环次数；严重衰减时考虑更换电池。",
        advice_en: "Compare design capacity and cycle count; consider replacement if severely degraded.",
        commands: &[
            "upower -i $(upower -e | grep BAT)",
            "cat /sys/class/power_supply/BAT0/cycle_count",
            "mi battery -d",
        ],
    },
    ProblemGuide {
        code: "network.errors",
        title_zh: "网络接口有错误或丢包",
        title_en: "Network interface has errors or drops",
        advice_zh: "检查线缆、驱动和链路速率；对比错误计数是否持续增长。",
        advice_en: "Check cable, driver and link speed; see whether error counters keep growing.",
        commands: &[
            "ip -s link",
            "ethtool -S <device>",
            "mi network -f <device> -d",
        ],
    },
    ProblemGuide {
        code: "kernel.tainted",
        title_zh: "内核已被标记为 tainted",
        title_en: "Kernel is tainted",
        advice_zh: "查看 taint 标志来源（专有驱动、强制模块等）；这不一定是故障。",
        advice_en: "Check the taint source (proprietary driver, forced module, etc.); it is not necessarily a fault.",
        commands: &[
            "cat /proc/sys/kernel/tainted",
            "dmesg | tail -80",
            "mi problem -f kernel.tainted -d",
        ],
    },
];

/// Find a guide by exact code or family prefix.
pub fn guide(code: &str) -> Option<&'static ProblemGuide> {
    GUIDES.iter().find(|guide| guide.code == code).or_else(|| {
        let family = code.split('.').next()?;
        GUIDES.iter().find(|guide| guide.code.starts_with(family))
    })
}

/// Render the code-specific inspection commands, substituting the device.
pub fn inspect_commands(code: &str, device: Option<&str>) -> Vec<String> {
    let Some(guide) = guide(code) else {
        return vec!["mi problem -d".to_string(), format!("mi explain {code}")];
    };
    let device = device.unwrap_or("<device>");
    let command_device = device
        .strip_prefix("pci:")
        .or_else(|| device.strip_prefix("usb:"))
        .unwrap_or(device);
    guide
        .commands
        .iter()
        .map(|command| {
            command
                .replace("<device>", command_device)
                .replace("<mount>", command_device)
        })
        .collect()
}

/// Short bilingual inspection hint.
pub fn inspect_hint(code: &str) -> String {
    guide(code)
        .map(|guide| format!("{} / {}", guide.title_zh, guide.title_en))
        .unwrap_or_else(|| {
            "Run mi problem -d for details / 运行 mi problem -d 查看详情".to_string()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_device() {
        let commands = inspect_commands("pci.no_driver", Some("pci:0000:00:08.0"));
        assert!(
            commands
                .iter()
                .any(|command| command.contains("0000:00:08.0"))
        );
        assert!(!commands.iter().any(|command| command.contains("pci:0000")));
    }

    #[test]
    fn finds_family_guides() {
        assert!(guide("pci.no_driver").is_some());
        assert!(guide("unknown.code").is_none());
    }
}
