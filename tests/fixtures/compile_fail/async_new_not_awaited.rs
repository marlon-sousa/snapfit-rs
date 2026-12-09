use std::sync::Arc;
use snapfit::container;

pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}

pub async fn open() -> Shop {
    Shop::new()
}
