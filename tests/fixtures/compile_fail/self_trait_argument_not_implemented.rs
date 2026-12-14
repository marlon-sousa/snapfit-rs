//! A deprecated container whose dispatched trait takes `Self`, which its
//! implementation does not implement the trait for: snapfit reports the
//! dispatched type and rustc the implementation, each naming the
//! container, never its hidden alias.

use std::marker::PhantomData;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Keeper<T> {
    fn kept(&self) -> Option<T>;
}

#[derive(Default)]
pub struct Pg<T>(PhantomData<T>);

impl<U> Keeper<u8> for Pg<U> {
    fn kept(&self) -> Option<u8> {
        None
    }
}

#[deprecated]
#[snapfit::container]
#[static_dispatch_for(Keeper<Self> as Keepers)]
pub struct Depot {
    #[singleton(implementation = Pg<Self>, build = default)]
    keeper: Arc<Keepers>,
}
