//! An async transient whose implementation's new is no future, received by
//! two transients: one error, at its async.
use std::sync::Arc;
pub trait Store: Send + Sync {}
pub struct Local;
impl Local { pub fn new() -> Self { Self } }
impl Store for Local {}
pub struct Cart;
impl Cart { pub fn new(_s: Arc<dyn Store>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Arc<dyn Store>) -> Self { Self } }
#[snapfit::container]
pub struct Shop {
    #[transient(async = true, implementation = Local)]
    store: Arc<dyn Store>,
    #[transient(deps = [store])]
    cart: Cart,
    #[transient(deps = [store])]
    till: Till,
}
