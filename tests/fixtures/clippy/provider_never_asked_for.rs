//! A container written through `macro_rules!` in a private module, whose
//! transients' providers nobody asks for, which no lint may report as never
//! constructed.

mod wiring {
    use std::sync::Arc;

    #[derive(Default)]
    pub struct Config;

    pub struct Cart;

    impl Cart {
        pub fn new(_config: Arc<Config>) -> Self {
            Self
        }
    }

    macro_rules! shop {
        ($shop:ident) => {
            #[snapfit::container(field_defaults(leaf_build = default))]
            pub struct $shop {
                #[singleton]
                config: Arc<Config>,

                #[transient(deps = [config])]
                cart: Cart,
            }
        };
    }

    shop!(Shop);
}

/// Opens a cart, through the container's getter alone.
pub fn open_cart() -> bool {
    let _cart = wiring::Shop::new().get_cart();
    true
}
