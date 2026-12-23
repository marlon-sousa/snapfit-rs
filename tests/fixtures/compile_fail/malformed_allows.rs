//! An allow that names no lint, on a container, on a singleton and on a
//! dispatched trait: rustc refuses each once, where the user wrote it.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[snapfit::container]
#[allow]
pub struct Shop {
    #[singleton(build = default)]
    #[allow = "deprecated"]
    config: Arc<Config>,
}

#[snapfit::static_dispatch]
#[allow]
pub trait Named {
    fn name(&self) -> u8;
}
