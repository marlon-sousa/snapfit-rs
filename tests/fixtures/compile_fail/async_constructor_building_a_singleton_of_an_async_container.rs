use std::sync::Arc;
use snapfit::container;

pub struct Clock;
impl Clock {
    pub async fn make() -> Self { Self }
}
pub struct Database;
impl Database {
    pub async fn connect() -> Self { Self }
}

#[container]
pub struct Shop {
    #[singleton(build = constructor(make))]
    clock: Arc<Clock>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
