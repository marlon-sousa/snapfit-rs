//! A deprecated transient built by a deprecated function: its getters are
//! deprecated, yet the function the user names in
//! `build = constructor(...)` still warns, once.

pub struct Config;

impl Config {
    #[deprecated = "use Config::loaded"]
    pub fn read() -> Self {
        Self
    }
}

#[snapfit::container]
pub struct Store {
    #[transient(build = constructor(read))]
    #[deprecated = "use the basket"]
    config: Config,
}
