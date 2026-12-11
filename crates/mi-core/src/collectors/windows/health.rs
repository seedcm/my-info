//! Aggregate health from Windows problems.

use std::sync::Arc;

use crate::context::Context;
use crate::model::Health;

use super::problem;

/// Cached aggregated health.
pub fn health(ctx: &Context) -> Arc<Health> {
    ctx.cached("windows.health", || {
        crate::collectors::health_from_problems(&problem::problems(ctx))
    })
}
