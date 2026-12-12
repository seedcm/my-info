//! Target selection for the application/process/window inspector.
//! 中文：PID、进程名、窗口标题、应用名目标过滤；多个条件取并集。
//!
//! 目标选择同时支持 PID、进程名、应用名和窗口标题。所有匹配条件取并集，
//! 这样用户可以只给一个条件，也可以组合多个条件做精确调试。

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
}

impl Targets {
    /// True when no target filter was requested.
    pub fn is_empty(&self) -> bool {
        self.pids.is_empty()
            && self.processes.is_empty()
            && self.windows.is_empty()
            && self.applications.is_empty()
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
        };
        assert!(targets.matches(42, "anything", "", None, None));
        assert!(targets.matches(1, "firefox-bin", "", None, None));
        assert!(targets.matches(2, "other", "", Some("chromium"), None));
        assert!(targets.matches(3, "other", "", Some("chrome"), Some("YouTube")));
        assert!(!targets.matches(4, "other", "", Some("terminal"), Some("shell")));
    }
}
