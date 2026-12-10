use std::sync::Arc;
use snapfit::container;

pub struct Database;

#[derive(Debug)]
pub struct Down;

impl std::fmt::Display for Down {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the database is down")
    }
}

impl std::error::Error for Down {}

impl Database {
    pub async fn connect() -> Result<Self, Down> {
        Ok(Self)
    }
}

#[container(field_defaults(fallible = true))]
pub struct Shop {
    #[singleton(build = constructor(connect))]
    db: Arc<Database>,
}
