//! Report orchestration.

use std::path::PathBuf;

use crate::collectors::{collect, platform_info};
use crate::context::Context;
use crate::model::Report;
use crate::privacy::Privacy;
use crate::sections::{Level, Sections};

/// Parameters for one report.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub sections: Sections,
    pub level: Level,
    pub privacy: Privacy,
    /// Milliseconds to sample CPU counters (0 disables sampling).
    pub cpu_sample_ms: u64,
    /// Upper bound for inventory device lists.
    pub device_limit: usize,
    /// Optional fixture root for tests and reproducible reports.
    pub root: Option<PathBuf>,
}

impl Default for Request {
    fn default() -> Self {
        Self {
            sections: Sections::ALL,
            level: Level::Normal,
            privacy: Privacy::standard(),
            cpu_sample_ms: 120,
            device_limit: 500,
            root: None,
        }
    }
}

impl Request {
    pub fn new(sections: Sections) -> Self {
        Self {
            sections,
            ..Self::default()
        }
    }

    pub fn with_level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn with_privacy(mut self, privacy: Privacy) -> Self {
        self.privacy = privacy;
        self
    }

    pub fn with_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = Some(root.into());
        self
    }
}

/// Stateless collection entry point.
pub struct Engine;

impl Engine {
    /// Collect a report for `request`.
    pub fn collect(request: &Request) -> Report {
        let mut context = Context::new(
            request.level,
            request.privacy,
            request.cpu_sample_ms,
            request.device_limit,
        );
        if let Some(root) = &request.root {
            context = context.with_root(root.clone());
        }

        let mut report = Report::new(
            platform_info(),
            request.privacy.label(),
            request.level.name(),
            request
                .sections
                .names()
                .into_iter()
                .map(str::to_string)
                .collect(),
        );
        report.generated_at = context.generated_at();

        collect(&context, request.sections, &mut report);
        sort_report(&mut report);
        report
    }
}

fn sort_report(report: &mut Report) {
    report.devices.sort_by(|left, right| {
        bus_rank(&left.bus)
            .cmp(&bus_rank(&right.bus))
            .then_with(|| left.id.cmp(&right.id))
    });
    report.problems.sort_by(|left, right| {
        severity_rank(&left.severity)
            .cmp(&severity_rank(&right.severity))
            .then_with(|| left.code.cmp(&right.code))
            .then_with(|| left.title.cmp(&right.title))
    });
    report.drivers.sort_by(|left, right| {
        right
            .devices
            .cmp(&left.devices)
            .then_with(|| left.name.cmp(&right.name))
    });
    report
        .disks
        .sort_by(|left, right| left.name.cmp(&right.name));
    report
        .networks
        .sort_by(|left, right| left.name.cmp(&right.name));
    report.gpus.sort_by(|left, right| {
        left.id
            .as_deref()
            .unwrap_or("")
            .cmp(right.id.as_deref().unwrap_or(""))
    });
    report.sensors.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| {
                left.chip
                    .as_deref()
                    .unwrap_or("")
                    .cmp(right.chip.as_deref().unwrap_or(""))
            })
            .then_with(|| left.name.cmp(&right.name))
    });
}

fn bus_rank(bus: &str) -> u8 {
    match bus {
        "pci" => 0,
        "usb" => 1,
        "platform" => 2,
        "acpi" => 3,
        _ => 4,
    }
}

fn severity_rank(severity: &str) -> u8 {
    match severity {
        crate::model::severity::CRITICAL => 0,
        crate::model::severity::WARNING => 1,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_report_on_the_host() {
        let request = Request::new(Sections::SYSTEM | Sections::CPU | Sections::MEMORY)
            .with_level(Level::Brief);
        let report = Engine::collect(&request);
        assert_eq!(report.schema, crate::model::SCHEMA_ID);
        assert_eq!(report.schema_version, crate::model::SCHEMA_VERSION);
        assert_eq!(report.privacy, "standard");
        assert_eq!(report.level, "brief");
        assert!(report.sections.contains(&"system".to_string()));
        assert!(!report.generated_at.is_empty());
        assert!(report.system.is_some() || report.cpu.is_some() || report.memory.is_some());
    }
}
