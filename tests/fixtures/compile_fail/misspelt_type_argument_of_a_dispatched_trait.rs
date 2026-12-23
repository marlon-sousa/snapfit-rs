use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<T> {}

pub struct Postgres;

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

impl<T> Store<T> for Postgres {}

#[container]
#[static_dispatch_for(Store<Ordr> as Orders)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    orders: Arc<Orders>,
}
