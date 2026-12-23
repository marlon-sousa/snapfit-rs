use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[container(r#mode = "async", mode = "sync", r#leaf_build = default)]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
