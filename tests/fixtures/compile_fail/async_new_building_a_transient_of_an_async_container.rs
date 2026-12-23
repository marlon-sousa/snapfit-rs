use std::sync::Arc;
use snapfit::container;

pub struct Database;
impl Database {
    pub async fn connect() -> Self { Self }
}
pub struct Session;
impl Session {
    pub async fn new() -> Self { Self }
}

#[container]
pub struct Shop {
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
    #[transient]
    session: Session,
}
