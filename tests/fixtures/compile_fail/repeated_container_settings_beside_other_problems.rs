use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub fn new() -> Self { Self } }
pub struct Database;
impl Database { pub fn new(_: Arc<Config>) -> Self { Self } }

#[container(
    concurrent_build = false,
    concurrent_build = false,
    field_defaults(fallible = false, fallible = false),
)]
pub struct App {
    #[singleton]
    config: Arc<Config>,
    #[singleton(deps = [confog])]
    db: Arc<Database>,
}
