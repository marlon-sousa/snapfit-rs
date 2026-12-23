use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

pub struct Postgres;

impl Database for Postgres {}

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    /// Opened over the network.
    #[singleton(async = true, implementations = [Postgres], build = factory)]
    db: Arc<Db>,
}
