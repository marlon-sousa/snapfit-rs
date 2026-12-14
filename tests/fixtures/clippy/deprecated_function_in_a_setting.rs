//! A deprecated singleton built by a deprecated function: the singleton's
//! allow covers only what snapfit writes from it, so the function the user
//! names in `build = constructor(...)` still warns, once.

use std::sync::Arc;

pub struct Config;

impl Config {
    #[deprecated = "use Config::loaded"]
    pub fn read() -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Store {
    #[singleton(build = constructor(read))]
    #[deprecated = "use the cart"]
    pub config: Arc<Config>,
}
