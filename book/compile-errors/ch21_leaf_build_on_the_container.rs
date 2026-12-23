use snapfit::container;
use std::sync::Arc;

#[derive(Default)]
pub struct ShopConfig;

#[container(leaf_build = default)]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,
}

fn main() {}
