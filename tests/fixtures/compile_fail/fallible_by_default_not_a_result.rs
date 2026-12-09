use std::sync::Arc;
use snapfit::container;

pub struct Config;

impl Config {
    pub fn new() -> Self {
        Self
    }
}

#[container(field_defaults(fallible = true))]
pub struct Settings {
    #[singleton]
    config: Arc<Config>,
}

pub struct Session;

impl Session {
    pub fn new() -> Self {
        Self
    }
}

#[container(field_defaults(fallible = true))]
pub struct Terminal {
    #[transient(error = std::io::Error)]
    session: Session,
}
