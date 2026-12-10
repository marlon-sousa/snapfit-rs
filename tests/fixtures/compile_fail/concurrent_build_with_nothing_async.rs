use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    crate = snapfit,
    concurrent_build = true,
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}
