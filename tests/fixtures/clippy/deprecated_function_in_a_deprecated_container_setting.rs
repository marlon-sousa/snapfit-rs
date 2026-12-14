//! A deprecated container whose singleton a deprecated function builds:
//! what snapfit writes names the container through an alias that allows
//! `deprecated`, so the function the user names in
//! `build = constructor(...)` still warns, once.

use std::sync::Arc;

pub struct Config;

impl Config {
    #[deprecated = "use Config::loaded"]
    pub fn read() -> Self {
        Self
    }
}

#[snapfit::container]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton(build = constructor(read))]
    config: Arc<Config>,
}
