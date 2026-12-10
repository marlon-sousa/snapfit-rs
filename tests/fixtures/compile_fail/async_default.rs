use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Database;

#[container]
pub struct Shop {
    #[singleton(async = true, build = default)]
    db: Arc<Database>,
}
