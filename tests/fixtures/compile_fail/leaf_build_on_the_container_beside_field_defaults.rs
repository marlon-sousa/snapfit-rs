use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[container(leaf_build = default, field_defaults(leaf_build = default))]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
