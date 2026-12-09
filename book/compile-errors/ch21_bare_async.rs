use snapfit::container;
use std::sync::Arc;

pub struct ShopConfig;

impl ShopConfig {
    pub async fn load() -> Self {
        Self
    }
}

#[container]
pub struct ShopContainer {
    #[singleton(async, build = constructor(load))]
    config: Arc<ShopConfig>,
}

fn main() {}
