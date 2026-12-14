use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    introspection = maybe,
    parent = 3,
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}

#[container(introspection = 1)]
pub struct Other {
    #[singleton]
    config: Arc<Config>,
}
