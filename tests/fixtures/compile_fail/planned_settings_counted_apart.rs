use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    parent = Root,
    introspection = true,
    concurrent_build = false,
    crate = a < b,
    concurrent_build = c > ::D,
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}
