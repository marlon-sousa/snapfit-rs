use std::sync::Arc;
use snapfit::container;
#[derive(Default)]
pub struct Config;
#[container("a", "b")]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
