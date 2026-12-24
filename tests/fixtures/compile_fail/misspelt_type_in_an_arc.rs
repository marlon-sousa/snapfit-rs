use snapfit::container;
use std::sync::Arc;

pub struct Config;

impl Config {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton]
    config: Arc<Confg>,
}
