use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

pub const LENGTH: usize = 4;

pub struct Postgres<T>(T);

impl Database for Postgres<[u8; LENGTH]> {}

impl Postgres<[u8; LENGTH]> {
    pub fn new() -> Self {
        Self([0; LENGTH])
    }
}

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(implementation = Postgres<[u8; LENGHT]>)]
    db: Arc<Db>,
}
