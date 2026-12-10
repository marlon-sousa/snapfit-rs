use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn new() -> Self { Self }
}
pub struct Database;
impl Database {
    pub async fn connect() -> Self { Self }
}

#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
