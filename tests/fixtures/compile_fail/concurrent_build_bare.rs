use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    concurrent_build,
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}
