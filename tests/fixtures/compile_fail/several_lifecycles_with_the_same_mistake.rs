use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[container]
pub struct App {
    #[singleton(build = default, fallible = maybe)]
    #[transient(build = default, fallible = maybe)]
    config: Arc<Config>,
}
