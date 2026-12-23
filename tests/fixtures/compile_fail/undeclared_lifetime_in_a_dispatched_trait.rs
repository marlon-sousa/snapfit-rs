use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<T> {}

pub struct Postgres;

impl<T> Store<T> for Postgres {}

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

#[container]
#[static_dispatch_for(Store<&'a str> as Orders)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    orders: Arc<Orders>,
}
