use snapfit::container;

#[derive(Clone)]
pub struct Database;

impl Database {
    pub async fn connect() -> Self {
        Self
    }
}

#[container]
pub struct ShopContainer {
    #[singleton(build = constructor(connect))]
    db: Database,
}

fn main() {}
