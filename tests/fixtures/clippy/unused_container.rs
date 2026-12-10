//! A library whose container sits in a private module and is never used,
//! whose transient's provider holds a singleton: no lint may report the
//! singleton's type as never constructed.

mod wiring {
    use std::sync::Arc;
    use snapfit::container;

    #[derive(Default)]
    pub struct Config;

    pub struct Cart;

    impl Cart {
        pub fn open<T>(_config: T) -> Self {
            Self
        }
    }

    #[container(field_defaults(leaf_build = default))]
    pub struct Shop {
        #[singleton]
        config: Arc<Config>,

        #[transient(deps = [config], build = constructor(open))]
        cart: Cart,
    }
}

/// Opens a cart without the container.
pub fn open_cart() -> bool {
    let _cart = wiring::Cart::open(0_u8);
    true
}
