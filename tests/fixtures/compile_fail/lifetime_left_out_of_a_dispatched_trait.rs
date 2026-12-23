use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<'x> {}

pub struct Postgres;

impl Store<'_> for Postgres {}

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

#[container]
#[static_dispatch_for(Store as Orders)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    orders: Arc<Orders>,
}
