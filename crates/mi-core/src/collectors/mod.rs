//! Collector framework and platform selection.
//!
//! Each collector owns one or more [`Sections`] and writes into a shared
//! [`Report`]. The registry is assembled at compile time for the target
//! platform, so the CLI and the API automatically expose only the information
//! the current system can provide.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::context::Context;
use crate::error::Result;
use crate::model::{Health, HealthCheck, PlatformInfo, Problem, Report, severity};
use crate::sections::Sections;

pub mod fallback;
#[cfg(any(target_os = "linux", target_os = "android", target_env = "ohos"))]
pub mod linux;
#[cfg(target_os = "windows")]
pub mod windows;

/// A source of one or more report sections.
pub trait Collector: Send + Sync {
    /// Stable identifier used in diagnostics.
    fn id(&self) -> &'static str;
    /// Sections this collector can fill.
    fn sections(&self) -> Sections;
    /// Collect into `report`. Collectors degrade gracefully and return an
    /// error only when the whole section cannot be produced.
    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()>;
}

#[cfg(any(target_os = "linux", target_os = "android", target_env = "ohos"))]
pub fn registry() -> Vec<Box<dyn Collector>> {
    linux::collectors()
}

#[cfg(target_os = "windows")]
pub fn registry() -> Vec<Box<dyn Collector>> {
    windows::collectors()
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "android",
    target_env = "ohos",
    target_os = "windows"
)))]
pub fn registry() -> Vec<Box<dyn Collector>> {
    fallback::collectors()
}

/// Run every collector that intersects the requested sections, isolating
/// panics so a single broken source cannot take down the whole report.
pub fn collect(ctx: &Context, sections: Sections, report: &mut Report) {
    for collector in registry() {
        if !sections.intersects(collector.sections()) {
            continue;
        }
        let outcome = catch_unwind(AssertUnwindSafe(|| collector.collect(ctx, report)));
        if outcome.is_err() {
            report.note(format!(
                "collector '{}' stopped unexpectedly; data may be incomplete",
                collector.id()
            ));
        }
    }
}

/// Aggregate problems into the stable health section shared by every backend.
pub fn health_from_problems(problems: &[Problem]) -> Health {
    let mut health = Health {
        status: "ok".to_string(),
        ..Health::default()
    };
    for problem in problems {
        match problem.severity.as_str() {
            severity::CRITICAL => health.criticals += 1,
            severity::WARNING => health.warnings += 1,
            _ => {}
        }
    }
    health.issues = health.warnings + health.criticals;
    health.status = if health.criticals > 0 {
        "critical".to_string()
    } else if health.warnings > 0 {
        "warning".to_string()
    } else {
        "ok".to_string()
    };

    let groups: [(&str, &str, &[&str]); 9] = [
        (
            "hardware.binding",
            "Device driver binding",
            &["pci.no_driver", "usb.no_driver", "pnp.no_driver"],
        ),
        (
            "hardware.identification",
            "Device identification",
            &["pci.unrecognised", "usb.unrecognised", "pnp.unknown"],
        ),
        (
            "pci.errors",
            "PCIe link and error state",
            &[
                "pci.aer_errors",
                "pci.runtime_error",
                "pci.link_downgraded",
                "pci.disabled",
            ],
        ),
        (
            "device.errors",
            "Device error state",
            &["pnp.error", "pnp.disabled"],
        ),
        (
            "thermal",
            "Thermal state",
            &["thermal.critical", "thermal.high", "thermal.warm"],
        ),
        (
            "storage",
            "Storage capacity",
            &["disk.full", "disk.low_space", "disk.health"],
        ),
        (
            "battery",
            "Battery state",
            &["battery.low", "battery.degraded"],
        ),
        ("network", "Network counters", &["network.errors"]),
        ("kernel", "Kernel state", &["kernel.tainted"]),
    ];

    for (code, title, codes) in groups {
        let matched: Vec<&Problem> = problems
            .iter()
            .filter(|problem| {
                codes.iter().any(|prefix| {
                    problem.code == *prefix
                        || (prefix.ends_with('.') && problem.code.starts_with(prefix))
                })
            })
            .collect();
        let criticals = matched
            .iter()
            .filter(|problem| problem.severity == severity::CRITICAL)
            .count();
        let warnings = matched
            .iter()
            .filter(|problem| problem.severity == severity::WARNING)
            .count();
        let status = if criticals > 0 {
            "critical"
        } else if warnings > 0 {
            "warning"
        } else {
            "ok"
        };
        let summary = if matched.is_empty() {
            format!("{title}: no issues detected")
        } else {
            format!(
                "{title}: {} finding(s), {} critical, {} warning",
                matched.len(),
                criticals,
                warnings
            )
        };
        health.checks.push(HealthCheck {
            code: code.to_string(),
            status: status.to_string(),
            summary,
        });
    }

    health.checks.push(HealthCheck {
        code: "overall".to_string(),
        status: health.status.clone(),
        summary: match health.status.as_str() {
            "critical" => format!(
                "{} critical issue(s), {} warning(s)",
                health.criticals, health.warnings
            ),
            "warning" => format!("{} warning(s)", health.warnings),
            _ => "No issues detected".to_string(),
        },
    });

    health
}

/// Describe the current platform and its capabilities.
pub fn platform_info() -> PlatformInfo {
    let family = if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_env = "ohos") {
        "ohos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "freebsd") {
        "freebsd"
    } else {
        "unknown"
    };
    let backend = if cfg!(target_os = "windows") {
        "powershell-cim"
    } else if cfg!(any(target_os = "linux", target_os = "android")) {
        "sysfs-procfs"
    } else {
        "fallback"
    };

    let mut capabilities: Vec<String> = registry()
        .iter()
        .flat_map(|collector| collector.sections().iter())
        .map(|section| section.name().to_string())
        .collect();
    capabilities.sort();
    capabilities.dedup();
    for feature in [
        "json",
        "text",
        "csv",
        "markdown",
        "html",
        "http-api",
        "web-ui",
        "multi-window",
        "watch",
        "redaction",
        "no-telemetry",
    ] {
        capabilities.push(feature.to_string());
    }

    PlatformInfo {
        family: family.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        backend: backend.to_string(),
        capabilities,
    }
}
