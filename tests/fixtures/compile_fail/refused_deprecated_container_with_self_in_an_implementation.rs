//! A deprecated container with a mistake, whose implementation names
//! `Self`: snapfit reports the mistake alone, since the alias of the
//! dispatched type it still writes names the container for `Self`, and
//! nothing warns of a deprecation.

use std::marker::PhantomData;
use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Store {
    fn name(&self) -> &'static str;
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
#[deprecated = "use Store"]
pub struct Depot {
    #[singleton(implementation = Pg<Self>, build = default)]
    store: Arc<Stores>,
    #[singleton(bogus = 1)]
    other: u8,
}
