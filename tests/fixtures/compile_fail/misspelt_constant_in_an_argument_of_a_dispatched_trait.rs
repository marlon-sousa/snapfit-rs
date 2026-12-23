use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store<T> {}

const LENGTH: usize = 4;

pub struct Postgres;

impl Postgres {
    pub fn new() -> Self {
        Self
    }
}

impl<T> Store<T> for Postgres {}

#[container]
#[static_dispatch_for(Store<[u8; LENGHT]> as Shelves)]
pub struct Shop {
    #[singleton(implementation = Postgres)]
    shelves: Arc<Shelves>,
}
