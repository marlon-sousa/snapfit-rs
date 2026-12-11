use std::sync::Arc;
use snapfit::container;

pub struct Config;
pub struct Database;

#[container]
pub struct App {
    #[singleton(deps = [missing])]
    db: Arc<Database>,

    #[singleton(context = Config)]
    config: Arc<Config>,
}
