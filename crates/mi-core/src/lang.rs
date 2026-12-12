//! Language selection and bilingual labels.
//! 中文：auto/en/zh/both 语言选择与字段标签翻译。
//!
//! Labels are translated at render time; data values (device names, process
//! names, paths) are never translated.  Help text is bilingual independently.

/// Output language.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    /// Follow LC_ALL / LC_MESSAGES / LANG (Chinese locale => zh).
    #[default]
    Auto,
    En,
    Zh,
    Both,
}

impl Language {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "auto" | "system" => Self::Auto,
            "en" | "english" => Self::En,
            "zh" | "cn" | "chinese" | "中文" => Self::Zh,
            "both" | "bilingual" | "双语" => Self::Both,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::Zh => "zh",
            Self::Both => "both",
        }
    }

    /// Resolve `Auto` using the process locale.
    pub fn effective(self) -> Self {
        match self {
            Self::Auto => {
                let locale = std::env::var("LC_ALL")
                    .ok()
                    .filter(|value| !value.is_empty())
                    .or_else(|| {
                        std::env::var("LC_MESSAGES")
                            .ok()
                            .filter(|value| !value.is_empty())
                    })
                    .or_else(|| std::env::var("LANG").ok().filter(|value| !value.is_empty()))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if locale.starts_with("zh") {
                    Self::Zh
                } else {
                    Self::En
                }
            }
            other => other,
        }
    }

    /// Translate one label. Unknown labels are left untouched.
    pub fn label(self, text: &str) -> String {
        match self.effective() {
            Self::En | Self::Auto => text.to_string(),
            Self::Zh => zh(text)
                .map(str::to_string)
                .unwrap_or_else(|| text.to_string()),
            Self::Both => match zh(text) {
                Some(chinese) => format!("{chinese} / {text}"),
                None => text.to_string(),
            },
        }
    }
}

/// Chinese label for a stable English label or section title.
pub fn zh(text: &str) -> Option<&'static str> {
    Some(match text {
        "All information" => "全部信息",
        "System" => "系统",
        "CPU" => "处理器",
        "Memory" => "内存",
        "GPU" => "显卡",
        "Disks" => "磁盘",
        "Network" => "网络",
        "Displays" => "显示",
        "Sensors" => "传感器",
        "Battery" => "电池",
        "Devices" => "设备",
        "Drivers" => "驱动",
        "Applications" => "应用与进程",
        "Target monitor" => "目标监控",
        "Host" => "主机",
        "Targets" => "目标",
        "Root processes" => "根进程",
        "Children" => "子进程",
        "CPU temperature" => "CPU 温度",
        "Process tree" => "进程树",
        "PPID" => "父 PID",
        "Depth" => "层级",
        "Geometry" => "几何位置",
        "Problems" => "问题",
        "Health" => "健康",
        "Sections" => "信息域",
        "No data" => "无数据",
        "privacy: standard" => "隐私: 标准",
        "privacy: strict" => "隐私: 严格",
        "privacy: revealed" => "隐私: 已显示",
        "Notes" => "说明",
        "Hostname" => "主机名",
        "OS" => "操作系统",
        "Version" => "版本",
        "Kernel" => "内核",
        "Architecture" => "架构",
        "Uptime" => "运行时间",
        "Boot time" => "启动时间",
        "Virtualization" => "虚拟化",
        "Firmware" => "固件",
        "Board" => "主板",
        "Chassis" => "机箱",
        "Timezone" => "时区",
        "Model" => "型号",
        "Vendor" => "厂商",
        "Cores" => "核心",
        "Sockets" => "插槽",
        "Max frequency" => "最大频率",
        "Usage" => "使用率",
        "Load average" => "平均负载",
        "Caches" => "缓存",
        "Features" => "特性",
        "Microcode" => "微码",
        "Logical processors" => "逻辑处理器",
        "Total" => "总计",
        "Used" => "已用",
        "Available" => "可用",
        "Cached" => "缓存",
        "Buffers" => "缓冲",
        "Swap" => "交换空间",
        "Modules" => "内存条",
        "NUMA nodes" => "NUMA 节点",
        "Locator" => "位置",
        "Size" => "大小",
        "Speed" => "速度",
        "Manufacturer" => "制造商",
        "Type" => "类型",
        "Node" => "节点",
        "CPUs" => "处理器",
        "Driver" => "驱动",
        "VRAM" => "显存",
        "Temp" => "温度",
        "Util" => "利用率",
        "Status" => "状态",
        "Refresh" => "刷新率",
        "Resolution" => "分辨率",
        "Connector" => "接口",
        "Interface" => "接口",
        "State" => "状态",
        "IPv4" => "IPv4",
        "IPv6" => "IPv6",
        "MAC" => "MAC",
        "RX" => "接收",
        "TX" => "发送",
        "Kind" => "类型",
        "Chip" => "芯片",
        "Sensor" => "传感器",
        "Value" => "数值",
        "Critical" => "严重",
        "Charge" => "电量",
        "Power" => "功率",
        "Remaining" => "剩余",
        "AC power" => "交流电源",
        "Bus" => "总线",
        "Device" => "设备",
        "IDs" => "标识",
        "Error" => "错误",
        "Address" => "地址",
        "Problem" => "问题",
        "Severity" => "级别",
        "Code" => "代码",
        "Detail" => "详情",
        "Inspect" => "排查",
        "Commands" => "命令",
        "Hint" => "提示",
        "Check" => "检查项",
        "Summary" => "摘要",
        "Warnings" => "警告",
        "Mounts" => "挂载点",
        "Mount" => "挂载点",
        "FS" => "文件系统",
        "Free" => "可用",
        "Processes" => "进程",
        "Windows" => "窗口",
        "PID" => "PID",
        "Application" => "应用",
        "Process" => "进程",
        "Threads" => "线程",
        "Started" => "启动时间",
        "Command" => "命令",
        "Title" => "标题",
        "Workspace" => "工作区",
        "Monitor" => "显示器",
        "Focused" => "焦点",
        "Mapped" => "已映射",
        "Hidden" => "隐藏",
        "Class" => "窗口类",
        "User" => "用户",
        "Window count" => "窗口数",
        "Refresh rate" => "刷新率",
        "No sections were requested." => "没有请求任何信息域。",
        "CPU information is not available." => "CPU 信息不可用。",
        "Memory information is not available." => "内存信息不可用。",
        "GPU information is not available." => "显卡信息不可用。",
        "Disk information is not available." => "磁盘信息不可用。",
        "Network information is not available." => "网络信息不可用。",
        "Display information is not available." => "显示信息不可用。",
        "Sensor information is not available." => "传感器信息不可用。",
        "No battery is present." => "未检测到电池。",
        "No battery devices were reported." => "没有报告电池设备。",
        "No devices were reported." => "没有报告设备。",
        "No drivers were reported." => "没有报告驱动。",
        "No problems detected." => "未检测到问题。",
        "No processes match the filter." => "没有匹配过滤条件的进程。",
        "No windows match the filter." => "没有匹配过滤条件的窗口。",
        "No devices match the filter." => "没有匹配过滤条件的设备。",
        "No drivers match the filter." => "没有匹配过滤条件的驱动。",
        "No problems match the filter." => "没有匹配过滤条件的问题。",
        "Process and window information is not available (try --process, --window or --pid)." => {
            "进程和窗口信息不可用（可尝试 --process、--window 或 --pid）。"
        }
        "CPU utilisation is not available (sampling may be disabled)." => {
            "CPU 使用率不可用（可能关闭了采样）。"
        }
        "Health information is not available." => "健康信息不可用。",
        "Run 'mi problem -d' or 'mi explain <code>' for details." => {
            "运行 'mi problem -d' 或 'mi explain <code>' 查看详情。"
        }
        "Run 'mi problem -d' or 'mi explain <code>' for inspection steps." => {
            "运行 'mi problem -d' 或 'mi explain <code>' 查看排查步骤。"
        }
        "Quality" => "质量",
        "Signal" => "信号",
        "Noise" => "噪声",
        "Window" => "窗口",
        "AC" => "交流",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_locale() {
        assert_eq!(Language::En.effective(), Language::En);
        assert_eq!(Language::Zh.effective(), Language::Zh);
        assert_eq!(Language::Both.label("Usage"), "使用率 / Usage");
        assert_eq!(Language::Zh.label("Usage"), "使用率");
        assert_eq!(Language::En.label("Usage"), "Usage");
    }
}
