//! A singleton and a transient that allow a lint, each a dependency of two
//! fields whose functions take another type: rustc reports each dependent
//! apart, naming its function, as it does with no allow.

use std::sync::Arc;

#[derive(Clone, Default)]
pub struct Config;

pub struct First;

impl First {
    pub fn new(_port: u32) -> Self {
        Self
    }
}

pub struct Second;

impl Second {
    pub fn new(_port: u32) -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Shop {
    #[singleton(build = default)]
    #[allow(deprecated)]
    config: Config,
    #[singleton(deps = [config])]
    first: Arc<First>,
    #[singleton(deps = [config])]
    second: Arc<Second>,
}

#[snapfit::container]
pub struct Stall {
    #[transient(build = default)]
    #[allow(deprecated)]
    fresh: Config,
    #[singleton(deps = [fresh])]
    first: Arc<First>,
    #[singleton(deps = [fresh])]
    second: Arc<Second>,
}
