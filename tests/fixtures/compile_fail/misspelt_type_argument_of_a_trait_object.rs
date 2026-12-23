use snapfit::container;
use std::sync::Arc;

pub trait Store<T> {}

pub struct Postgres;

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

impl<T> Store<T> for Postgres {}

#[container]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    orders: Arc<dyn Store<Ordr>>,
}
