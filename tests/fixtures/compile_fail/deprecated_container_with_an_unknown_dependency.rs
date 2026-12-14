//! A deprecated container whose deprecated singleton depends on a field it
//! does not hold: snapfit reports the dependency, and nothing warns of the
//! deprecations.

use std::sync::Arc;

pub struct Config;

impl Config {
    pub fn new(_missing: Arc<Config>) -> Self {
        Self
    }
}

#[snapfit::container]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton(deps = [missing])]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
}
