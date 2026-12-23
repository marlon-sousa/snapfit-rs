use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

#[container]
#[static_dispatch_for(Database as Db)]
#[extend_static_dispatch(Db, [Mok])]
pub struct Shop {
    #[singleton(implementation = Postgre)]
    db: Arc<Db>,
}
