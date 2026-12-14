use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;

#[container]
pub struct App {
    #[singleton(build = default, build = default)]
    #[transient(fallible = maybe)]
    config: Arc<Config>,
}
