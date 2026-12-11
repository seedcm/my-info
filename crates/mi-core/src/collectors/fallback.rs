//! Minimal collector for platforms without a dedicated backend.

use crate::context::Context;
use crate::error::Result;
use crate::model::{PlatformInfo, Report, SystemInfo};
use crate::sections::Sections;

use super::Collector;

struct FallbackSystem;

impl Collector for FallbackSystem {
    fn id(&self) -> &'static str {
        "fallback.system"
    }

    fn sections(&self) -> Sections {
        Sections::SYSTEM
    }

    fn collect(&self, _ctx: &Context, report: &mut Report) -> Result<()> {
        report.system = Some(SystemInfo {
            name: Some(std::env::consts::OS.to_string()),
            ..SystemInfo::default()
        });
        report.note("No dedicated hardware backend is available for this platform.");
        Ok(())
    }
}

pub fn collectors() -> Vec<Box<dyn Collector>> {
    vec![Box::new(FallbackSystem)]
}

pub fn platform_info() -> PlatformInfo {
    PlatformInfo {
        family: std::env::consts::OS.to_string(),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        backend: "fallback".to_string(),
        capabilities: Vec::new(),
    }
}
