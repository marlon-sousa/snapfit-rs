use std::sync::Arc;
use snapfit::container;

pub struct Clock;

impl Clock {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton]
    clock: Arc<Clock>,
    #[singleton(build = constructor(connect))]
    db: Arc<Database>,
}
