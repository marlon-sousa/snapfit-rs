use snapfit::container;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(build = factory, implementations = [
        Postgre,
        Mok,
    ])]
    db: Arc<Db>,
}

impl ShopFactories for Shop {
    fn build_db(_inputs: ShopDbInputs) -> Arc<Db> {
        todo!()
    }
}
