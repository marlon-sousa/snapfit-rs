use std::sync::Arc;
use snapfit::container;

pub struct Database;

impl Database {
    pub async fn new() -> Self {
        Self
    }
}

macro_rules! shop {
    ($service:ty) => {
        #[container]
        pub struct Shop {
            #[singleton]
            db: Arc<$service>,
        }
    };
}

shop!(Database);
