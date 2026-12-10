use std::sync::Arc;
use snapfit::container;
#[derive(Default)]
pub struct Config;
#[derive(Default)]
pub struct Db;
#[container(mode = "async", leaf_build = default)]
pub struct Pantry {
    #[singleton(bogus, other)]
    config: Arc<Config>,
    #[transient(bogus, other)]
    db: Db,
}
