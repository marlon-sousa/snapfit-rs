use std::sync::Arc;
use snapfit::container;
#[derive(Default)]
pub struct Config;
#[container(field_defaults(bogus, other = 1), mode = "async", leaf_build = default)]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
