use std::sync::Arc;
use snapfit::container;

#[snapfit::static_dispatch]
pub trait Database {
    fn source(&self) -> &'static str;
}

pub struct MySql;
impl MySql { pub fn new() -> Self { Self } }
impl Database for MySql { fn source(&self) -> &'static str { "mysql" } }

#[container]
#[static_dispatch_for(Database as Db)]
#[extend_static_dispatch(Db, [(a b), std::collections::HashMap<u8, Vec<(a b)>>, impl Database])]
pub struct Shop {
    #[singleton(implementation = MySql)]
    db: Arc<Db>,
}
