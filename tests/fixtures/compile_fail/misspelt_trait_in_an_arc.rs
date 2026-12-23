use snapfit::container;
use std::sync::Arc;

pub struct Postgres;

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    db: Arc<dyn Databse>,
}
