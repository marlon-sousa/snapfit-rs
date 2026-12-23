//! `expect(deprecated)` where the struct names no deprecated type: on a
//! container that holds one in a transient alone, on a singleton whose
//! implementation alone is deprecated, and on one whose constructor alone is.
//! What snapfit writes stays quiet, and rustc reports each expectation, which
//! the struct never fulfils, but none on a transient, which the struct drops.

use std::sync::Arc;

use snapfit::container;

#[deprecated]
#[derive(Default)]
pub struct Old;

pub trait Store: Send + Sync {}

#[allow(deprecated)]
impl Store for Old {}

#[derive(Default)]
pub struct Cart;

impl Cart {
    #[deprecated]
    pub fn open() -> Self {
        Self
    }
}

#[container]
#[expect(deprecated)]
pub struct Shop {
    #[transient(build = default)]
    fresh: Old,
}

#[container]
pub struct Stall {
    #[expect(deprecated)]
    #[singleton(implementation = Old, build = default)]
    store: Arc<dyn Store>,
    #[singleton(build = constructor(open))]
    #[expect(deprecated)]
    kept: Arc<Cart>,
    #[transient(build = default)]
    #[expect(deprecated)]
    cart: Cart,
}
