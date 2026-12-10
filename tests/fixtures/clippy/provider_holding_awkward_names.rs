//! A transient whose provider holds singletons named with a raw identifier,
//! named `clone`, and named and typed through `macro_rules!`, which the
//! provider's `Clone` reads by those names.

use std::sync::Arc;

#[derive(Default)]
pub struct Config;

#[derive(Default, Clone)]
pub struct Copier;

#[derive(Default)]
pub struct Prices;

pub struct Cart;

impl Cart {
    pub fn new(_config: Arc<Config>, _copier: Copier, _prices: Arc<Prices>) -> Self {
        Self
    }
}

macro_rules! shop {
    ($prices:ident: $ty:ty) => {
        #[snapfit::container(field_defaults(leaf_build = default))]
        pub struct Shop {
            #[singleton]
            r#type: Arc<Config>,

            #[singleton]
            clone: Copier,

            #[singleton]
            $prices: $ty,

            #[transient(deps = [r#type, clone, $prices])]
            cart: Cart,
        }
    };
}

shop!(prices: Arc<Prices>);

/// Opens a cart on another thread, from a clone of the cart's provider.
pub fn open_cart_elsewhere() -> bool {
    let carts = Shop::new().get_cart_provider();
    let copy = ::std::clone::Clone::clone(&carts.clone());
    std::thread::spawn(move || copy.get()).join().is_ok()
}
