use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }

#[container(
    concurrent_build{true},
    field_defaults(async[true]),
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
}
