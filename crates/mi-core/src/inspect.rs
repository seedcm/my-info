//! Target selection for the application/process/window inspector.
//! 中文：PID、进程名、窗口标题、应用名目标过滤；多个条件取并集。
//!
//! 目标选择同时支持 PID、进程名、应用名和窗口标题。所有匹配条件取并集，
//! 这样用户可以只给一个条件，也可以组合多个条件做精确调试。

/// How many descendants of matched target roots to include.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChildPolicy {
    #[default]
    None,
    /// Include direct children only.
    Direct,
    /// Include descendants up to and including this depth.
    Depth(u32),
    /// Include every descendant.
    All,
}

impl ChildPolicy {
    pub fn from_name(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "none" | "no" | "off" | "0" => Some(Self::None),
            "direct" | "children" | "1" => Some(Self::Direct),
            "all" | "descendants" | "tree" | "inf" | "infinite" => Some(Self::All),
            other => other.parse::<u32>().ok().map(Self::Depth),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Direct => "direct",
            Self::Depth(depth) => match depth {
                0 => "none",
                1 => "direct",
                2 => "depth=2",
                3 => "depth=3",
                4 => "depth=4",
                5 => "depth=5",
                6 => "depth=6",
                7 => "depth=7",
                8 => "depth=8",
                _ => "depth",
            },
            Self::All => "all",
        }
    }

    /// Actual policy label, including numeric depth.
    pub fn label(self) -> String {
        match self {
            Self::None => "none".to_string(),
            Self::Direct => "direct".to_string(),
            Self::Depth(depth) => format!("depth={depth}"),
            Self::All => "all".to_string(),
        }
    }

    /// True when a descendant at `depth` (1 = direct child) is included.
    pub const fn includes(self, depth: u32) -> bool {
        match self {
            Self::None => false,
            Self::Direct => depth <= 1,
            Self::Depth(limit) => depth <= limit,
            Self::All => true,
        }
    }
}

/// Filters used when collecting the `app` section.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Targets {
    /// Exact process IDs.
    pub pids: Vec<u32>,
    /// Case-insensitive process name or command-line substring.
    pub processes: Vec<String>,
    /// Case-insensitive window title/class substring.
    pub windows: Vec<String>,
    /// Case-insensitive application/process/window class substring.
    pub applications: Vec<String>,
    /// Generic monitor query: process name, window class/title (not command line).
    pub queries: Vec<String>,
    /// Include descendants of matched root processes.
    pub children: ChildPolicy,
}

impl Targets {
    /// True when no target filter was requested.
    pub fn is_empty(&self) -> bool {
        self.pids.is_empty()
            && self.processes.is_empty()
            && self.windows.is_empty()
            && self.applications.is_empty()
            && self.queries.is_empty()
    }

    /// Merge another target set, preserving first-seen order.
    pub fn merge(&mut self, other: &Targets) {
        for pid in &other.pids {
            self.push_pid(*pid);
        }
        for value in &other.processes {
            if !self.processes.contains(value) {
                self.processes.push(value.clone());
            }
        }
        for value in &other.windows {
            if !self.windows.contains(value) {
                self.windows.push(value.clone());
            }
        }
        for value in &other.applications {
            if !self.applications.contains(value) {
                self.applications.push(value.clone());
            }
        }
        for value in &other.queries {
            if !self.queries.contains(value) {
                self.queries.push(value.clone());
            }
        }
        if other.children != ChildPolicy::None {
            self.children = other.children;
        }
    }

    /// Human-readable target filter summary.
    pub fn describe(&self) -> Vec<String> {
        let mut parts = Vec::new();
        if !self.pids.is_empty() {
            parts.push(format!(
                "pid={}",
                self.pids
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if !self.processes.is_empty() {
            parts.push(format!("process={}", self.processes.join(",")));
        }
        if !self.windows.is_empty() {
            parts.push(format!("window={}", self.windows.join(",")));
        }
        if !self.applications.is_empty() {
            parts.push(format!("application={}", self.applications.join(",")));
        }
        if !self.queries.is_empty() {
            parts.push(format!("target={}", self.queries.join(",")));
        }
        if self.children != ChildPolicy::None {
            parts.push(format!("children={}", self.children.label()));
        }
        parts
    }

    /// Add a PID, ignoring duplicates.
    pub fn push_pid(&mut self, pid: u32) {
        if !self.pids.contains(&pid) {
            self.pids.push(pid);
        }
    }

    /// True when a process/window pair matches any target filter.
    pub fn matches(
        &self,
        pid: u32,
        process: &str,
        command: &str,
        class: Option<&str>,
        title: Option<&str>,
    ) -> bool {
        if self.pids.contains(&pid) {
            return true;
        }
        let process = process.to_ascii_lowercase();
        let command = command.to_ascii_lowercase();
        let class = class.unwrap_or("").to_ascii_lowercase();
        let title = title.unwrap_or("").to_ascii_lowercase();
        let hits = |needle: &str| {
            let needle = needle.to_ascii_lowercase();
            process.contains(&needle)
                || command.contains(&needle)
                || class.contains(&needle)
                || title.contains(&needle)
        };
        self.processes.iter().any(|needle| hits(needle))
            || self.applications.iter().any(|needle| hits(needle))
            || self.queries.iter().any(|needle| {
                let needle = needle.to_ascii_lowercase();
                process.contains(&needle) || class.contains(&needle) || title.contains(&needle)
            })
            || self.windows.iter().any(|needle| {
                class.contains(&needle.to_ascii_lowercase())
                    || title.contains(&needle.to_ascii_lowercase())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_union_of_targets() {
        let targets = Targets {
            pids: vec![42],
            processes: vec!["firefox".into()],
            windows: vec!["youtube".into()],
            applications: vec!["chromium".into()],
            ..Targets::default()
        };
        assert!(targets.matches(42, "anything", "", None, None));
        assert!(targets.matches(1, "firefox-bin", "", None, None));
        assert!(targets.matches(2, "other", "", Some("chromium"), None));
        assert!(targets.matches(3, "other", "", Some("chrome"), Some("YouTube")));
        assert!(!targets.matches(4, "other", "", Some("terminal"), Some("shell")));
    }

    #[test]
    fn queries_and_child_policy() {
        let targets = Targets {
            queries: vec!["firefox".into()],
            children: ChildPolicy::All,
            ..Targets::default()
        };
        assert!(targets.matches(1, "firefox-bin", "", None, None));
        assert!(targets.matches(2, "other", "", Some("firefox"), None));
        assert!(!targets.matches(3, "other", "firefox --foo", None, None));
        assert!(ChildPolicy::Direct.includes(1));
        assert!(!ChildPolicy::Direct.includes(2));
        assert!(ChildPolicy::Depth(2).includes(2));
        assert!(!ChildPolicy::Depth(2).includes(3));
    }
}
