//! Containers whose singletons list a transient, and so receive its
//! provider: through `new`, a factory and a builder.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use snapfit::container;

pub mod box_office;
pub mod front_desk;
pub mod opening_night;

static NEXT_CART_ID: AtomicUsize = AtomicUsize::new(1);

pub struct ShopConfig;

impl ShopConfig {
    pub fn new() -> Self {
        Self
    }
}

/// A short-lived value with an id of its own, so that two carts can be told apart.
pub struct Cart {
    pub id: usize,
    pub config: Arc<ShopConfig>,
}

impl Cart {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self {
            id: NEXT_CART_ID.fetch_add(1, Ordering::Relaxed),
            config,
        }
    }
}

/// A service built once that starts a new cart for every customer, and
/// derives `Debug` through the provider it holds.
#[derive(Debug)]
pub struct Checkout {
    carts: ShopCartProvider,
}

impl Checkout {
    pub fn new(carts: ShopCartProvider) -> Self {
        Self { carts }
    }

    pub fn start(&self) -> Cart {
        self.carts.get()
    }
}

/// The checkout is declared before the config its provider holds, which the
/// container builds first.
#[container]
pub struct Shop {
    #[singleton(deps = [cart])]
    checkout: Arc<Checkout>,

    #[transient(deps = [config])]
    cart: Cart,

    #[singleton]
    config: Arc<ShopConfig>,
}

/// The same shop, whose till is built by a factory and whose kiosk by a builder.
pub mod counters {
    use std::sync::Arc;

    use snapfit::container;

    use super::{Cart, ShopConfig};

    /// A till that a factory builds from the provider of the cart it rings up.
    pub struct Till {
        pub carts: CountersCartProvider,
    }

    /// A kiosk that a builder builds, its setter taking the provider of the cart.
    #[derive(typed_builder::TypedBuilder)]
    pub struct Kiosk {
        pub carts: CountersCartProvider,
    }

    #[container]
    pub struct Counters {
        #[singleton]
        config: Arc<ShopConfig>,

        #[transient(deps = [config])]
        cart: Cart,

        #[singleton(deps = [cart], build = factory)]
        till: Arc<Till>,

        #[singleton(deps = [carts = cart], build = builder)]
        kiosk: Arc<Kiosk>,
    }

    impl CountersFactories for Counters {
        fn build_till(inputs: CountersTillInputs) -> Arc<Till> {
            Arc::new(Till { carts: inputs.cart })
        }
    }
}
