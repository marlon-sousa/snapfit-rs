use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

pub struct Postgres<'a>(&'a str);

impl Database for Postgres<'_> {}

impl Postgres<'_> {
    pub fn new() -> Self {
        Self("orders")
    }
}

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    db: Arc<Db>,
}
