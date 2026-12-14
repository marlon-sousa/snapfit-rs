//! A container deprecated through `cfg_attr`, with two mistakes, whose
//! implementations and trait argument name `Self`: snapfit reports the mistakes alone, since
//! the alias of the dispatched type it still writes names the container
//! for `Self` under the same condition's allow, and nothing warns of a
//! deprecation.

use std::marker::PhantomData;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store {
    fn name(&self) -> &'static str;
}

#[snapfit::static_dispatch]
pub trait Keeper<T> {
    fn kept(&self) -> Option<T>;
}

impl<T, U> Keeper<T> for Pg<U> {
    fn kept(&self) -> Option<T> {
        None
    }
}

#[derive(Default)]
pub struct Pg<T>(PhantomData<T>);

impl<T> Store for Pg<T> {
    fn name(&self) -> &'static str {
        "pg"
    }
}

#[snapfit::container]
#[static_dispatch_for(Store as Stores)]
#[static_dispatch_for(Keeper<Self> as Keepers)]
#[cfg_attr(all(), deprecated = "use Store")]
pub struct Depot {
    #[singleton(implementation = Pg<Self>, build = default)]
    store: Arc<Stores>,
    #[singleton(bogus = 1)]
    other: u8,
    #[singleton(build = factory, implementations = [Pg<Self>, Pg<u8>], also_bogus)]
    chosen: Arc<Stores>,
}
