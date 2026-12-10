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

#[container]
pub struct Shop {
    #[singleton(fallible = true, build = constructor(connect))]
    db: Arc<Database>,
}
