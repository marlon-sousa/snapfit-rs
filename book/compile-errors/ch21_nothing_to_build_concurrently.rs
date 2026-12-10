use snapfit::container;
use std::sync::Arc;

pub struct ShopConfig;

impl ShopConfig {
    pub fn new() -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,
}

fn main() {}
