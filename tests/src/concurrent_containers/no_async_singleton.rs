//! Containers that say `concurrent_build` with no async singletons to
//! overlap: one with nothing async, and one whose only async field is a
//! transient.

use std::sync::Arc;

use snapfit::container;

use super::{Database, Settings};

/// A container with nothing async, which says it builds one after another.
#[container(concurrent_build = false)]
pub struct Counter {
    #[singleton(build = default)]
    settings: Arc<Settings>,
}

/// Sync singletons, and a database connected afresh, by an async
/// transient, each time it is asked for.
#[container(concurrent_build = true)]
pub struct Kiosk {
    #[singleton(build = default)]
    settings: Arc<Settings>,
    #[transient(deps = [settings], async = true, build = constructor(connect))]
    database: Database,
}
