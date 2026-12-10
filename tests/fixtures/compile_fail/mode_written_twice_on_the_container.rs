use std::sync::Arc;
use snapfit::container;

pub struct Config;

#[container(mode = "async", mode = "sync")]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,
}
