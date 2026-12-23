use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container]
pub struct App {
    #[snapfit::container]
    #[singleton]
    config: Arc<Config>,
}
