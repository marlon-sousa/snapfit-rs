use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(parent[Root])]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}

#[container(introspection(true))]
pub struct Other {
    #[singleton]
    config: Arc<Config>,
}

#[container(introspection[false])]
pub struct Third {
    #[singleton]
    config: Arc<Config>,
}
