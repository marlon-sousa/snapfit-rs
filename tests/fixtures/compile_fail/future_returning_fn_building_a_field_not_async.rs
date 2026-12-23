use std::future::Future;
use std::sync::Arc;
use snapfit::container;

pub struct Database;
impl Database {
    pub fn connect() -> impl Future<Output = Database> { async { Database } }
}

#[container]
pub struct Shop {
    #[singleton(build = constructor(connect))]
    db: Arc<Database>,
}
