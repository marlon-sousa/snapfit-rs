use snapfit::container;
use std::marker::PhantomData;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Database {}

pub struct Pool<T>(PhantomData<T>);

impl<T> Database for Pool<T> {}

#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(implementation = Pool<Confg>)]
    db: Arc<Db>,
}
