//! Windows collectors backed by a single read-only PowerShell/CIM query.

use super::Collector;
use crate::context::Context;
use crate::model::Report;
use crate::sections::Sections;

mod health;
mod problem;
mod ps;
mod sections;

type Apply = fn(&Context, &mut Report);

struct Backend {
    id: &'static str,
    sections: Sections,
    apply: Apply,
}

impl Collector for Backend {
    fn id(&self) -> &'static str {
        self.id
    }

    fn sections(&self) -> Sections {
        self.sections
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> crate::Result<()> {
        if let Some(error) = &ps::snapshot(ctx).error {
            report.note(format!("Windows CIM query failed: {error}"));
        }
        (self.apply)(ctx, report);
        Ok(())
    }
}

pub fn collectors() -> Vec<Box<dyn Collector>> {
    vec![
        Box::new(Backend {
            id: "windows.system",
            sections: Sections::SYSTEM,
            apply: sections::system,
        }),
        Box::new(Backend {
            id: "windows.cpu",
            sections: Sections::CPU,
            apply: sections::cpu,
        }),
        Box::new(Backend {
            id: "windows.memory",
            sections: Sections::MEMORY,
            apply: sections::memory,
        }),
        Box::new(Backend {
            id: "windows.gpu",
            sections: Sections::GPU,
            apply: sections::gpu,
        }),
        Box::new(Backend {
            id: "windows.storage",
            sections: Sections::DISK,
            apply: sections::storage,
        }),
        Box::new(Backend {
            id: "windows.network",
            sections: Sections::NETWORK,
            apply: sections::network,
        }),
        Box::new(Backend {
            id: "windows.display",
            sections: Sections::DISPLAY,
            apply: sections::display,
        }),
        Box::new(Backend {
            id: "windows.battery",
            sections: Sections::BATTERY,
            apply: sections::battery,
        }),
        Box::new(Backend {
            id: "windows.sensor",
            sections: Sections::SENSOR,
            apply: sections::sensor,
        }),
        Box::new(Backend {
            id: "windows.device",
            sections: Sections::DEVICE,
            apply: sections::device,
        }),
        Box::new(Backend {
            id: "windows.app",
            sections: Sections::APP,
            apply: sections::app,
        }),
        Box::new(Backend {
            id: "windows.driver",
            sections: Sections::DRIVER,
            apply: sections::driver,
        }),
        Box::new(Backend {
            id: "windows.problem",
            sections: Sections::PROBLEM,
            apply: |ctx, report| {
                report.problems = (*problem::problems(ctx)).clone();
            },
        }),
        Box::new(Backend {
            id: "windows.health",
            sections: Sections::HEALTH,
            apply: |ctx, report| {
                report.health = Some((*health::health(ctx)).clone());
            },
        }),
    ]
}
