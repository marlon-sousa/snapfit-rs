use std::sync::Arc;
use snapfit::container;

pub struct Config;

impl Config {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Pantry {
    #[singleton(bogus, other = 3)]
    config: Arc<Config>,
}
