use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Database {
    fn name(&self) -> &'static str;
}

pub struct Postgres;
impl Postgres { pub fn new() -> Self { Self } }
impl Database for Postgres {
    fn name(&self) -> &'static str { "postgres" }
}

#[container]
#[static_dispatch_for[Database as Db]]
#[extend_static_dispatch{Db, [Postgres]}]
pub struct App {
    #[singleton]
    db: Arc<Postgres>,
}
