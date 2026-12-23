use snapfit::container;
use std::marker::PhantomData;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

pub struct Pool<T>(PhantomData<T>);

impl<T> Database for Pool<T> {}

#[container]
#[static_dispatch_for(Database as Db)]
#[allow(deprecated)]
pub struct Shop {
    #[singleton(implementation = Pool<Confg>)]
    #[allow(deprecated)]
    db: Arc<Db>,
}
