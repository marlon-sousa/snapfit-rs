//! Chapter 18: a field built by `Default` that the container's `field_defaults` make async.

use snapfit::container;
use std::sync::Arc;

#[derive(Default)]
pub struct ShopConfig;

pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Self {
        Self
    }
}

#[container(field_defaults(async = true))]
pub struct ShopContainer {
    #[singleton(build = default)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,
}

fn main() {}
