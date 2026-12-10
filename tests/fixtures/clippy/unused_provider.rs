//! A library whose container sits in a private module and whose transient's
//! provider nobody asks for a value, so that rustc 1.85 would report each
//! singleton the provider holds as never read.

mod wiring {
    use std::sync::Arc;
    use snapfit::container;

    #[derive(Default)]
    pub struct Config;

    pub struct Cart {
        pub config: Arc<Config>,
    }

    impl Cart {
        pub fn new(config: Arc<Config>) -> Self {
            Self { config }
        }
    }

    #[container(field_defaults(leaf_build = default))]
    pub struct Shop {
        #[singleton]
        config: Arc<Config>,

        #[transient(deps = [config])]
        cart: Cart,
    }
}

/// Opens a cart, through the container's getter alone.
pub fn open_cart() -> bool {
    let cart = wiring::Shop::new().get_cart();
    std::sync::Arc::strong_count(&cart.config) > 1
}
