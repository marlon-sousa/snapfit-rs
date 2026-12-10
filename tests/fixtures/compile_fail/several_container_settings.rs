use std::sync::Arc;
use snapfit::container;

pub struct Config;

#[container(concurrent_build = "yes", field_defaults(leaf_build = factory))]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
}
