use std::sync::Arc;
use snapfit::container;
#[derive(Default)]
pub struct Config;
#[container]
pub struct Pantry {
    #[singleton("x", 3, bogus)]
    config: Arc<Config>,
}
