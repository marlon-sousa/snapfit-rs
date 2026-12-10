use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[container(mode = "async", leaf_build = default)]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
