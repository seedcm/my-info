//! Aggregate health derived from detected problems.

use std::sync::Arc;

use crate::context::Context;
use crate::model::{Health, Report};
use crate::sections::Sections;

use super::Collector;
use super::problem;

pub struct HealthCollector;

impl Collector for HealthCollector {
    fn id(&self) -> &'static str {
        "linux.health"
    }

    fn sections(&self) -> Sections {
        Sections::HEALTH
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> crate::Result<()> {
        report.health = Some((*health(ctx)).clone());
        Ok(())
    }
}

/// Cached aggregated health.
pub fn health(ctx: &Context) -> Arc<Health> {
    ctx.cached("linux.health", || {
        crate::collectors::health_from_problems(&problem::problems(ctx))
    })
}
