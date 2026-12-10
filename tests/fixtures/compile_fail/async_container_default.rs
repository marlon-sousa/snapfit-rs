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

pub fn by_default() -> Shop {
    <Shop as Default>::default()
}

pub fn as_a_container() -> Shop {
    <Shop as snapfit::Container>::new()
}
