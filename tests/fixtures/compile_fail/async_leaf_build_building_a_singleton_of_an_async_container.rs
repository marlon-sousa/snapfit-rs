use std::sync::Arc;
use snapfit::container;

pub struct Archive;
impl Archive {
    pub async fn open() -> Self { Self }
}
pub struct Database;
impl Database {
    pub async fn connect() -> Self { Self }
}

#[container(field_defaults(leaf_build = constructor(open)))]
pub struct Library {
    #[singleton]
    archive: Arc<Archive>,
    #[singleton(async = true, build = constructor(connect))]
    db: Arc<Database>,
}
