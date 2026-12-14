use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container]
pub struct App {
    #[singleton(build = builder{foo = bar})]
    config: Arc<Config>,
    #[singleton(build(builder(foo)))]
    other: Arc<Config>,
}
