use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;
pub struct Database;
impl Database { pub fn new(_: Arc<Config>) -> Self { Self } }

#[container(crate = snapfit, crate = snapfit)]
pub struct App {
    #[singleton(build = default, build = default)]
    config: Arc<Config>,
    #[singleton(deps = [confog])]
    db: Arc<Database>,
}
