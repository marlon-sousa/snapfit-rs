use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(crate[snapfit])]
pub struct App {
    #[singleton(build(default))]
    config: Arc<Config>,
    #[singleton(build[constructor(open)])]
    other: Arc<Config>,
    #[singleton(build{})]
    third: Arc<Config>,
}
