use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Region;

#[derive(Default)]
pub struct Config;

#[container(field_defaults(async = true, fallible = true))]
pub struct Shop {
    #[singleton(build = default)]
    region: Arc<Region>,

    #[singleton(async = false, fallible = false, build = default)]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build = default, async = true))]
pub struct Depot {
    #[singleton]
    region: Arc<Region>,

    #[singleton(async = false)]
    config: Arc<Config>,
}

#[container(field_defaults(leaf_build = default))]
pub struct Kiosk {
    #[singleton(async = true)]
    region: Arc<Region>,
}

#[container(field_defaults(fallible = true))]
pub struct Stall {
    #[singleton(async = true, build = default)]
    region: Arc<Region>,
}
