use std::sync::Arc;
use snapfit::container;

pub struct Database;

impl Database {
    pub fn connect() -> Self {
        Self
    }
}

pub struct Clock;

impl Clock {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
    #[singleton(fallible = true, async = true)]
    clock: Arc<Clock>,
}
