use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Self { Self }
}
pub struct Database;
impl Database {
    pub async fn new() -> Self { Self }
}

#[container(field_defaults(async = true))]
pub struct Shop {
    #[singleton(async = false)]
    clock: Arc<Clock>,
    #[singleton]
    db: Arc<Database>,
}
