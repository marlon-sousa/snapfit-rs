//! Containers whose singletons list a transient, and so receive its
//! provider: through `new`, a factory and a builder.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use snapfit::container;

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

/// A box office whose ticket can fail to be issued, handed to its counter as
/// a provider whose `get` returns the ticket's `Result`.
pub mod box_office {
    use std::error::Error;
    use std::fmt;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use snapfit::{BuildError, container};

    #[derive(Debug)]
    pub struct SoldOut;

    impl fmt::Display for SoldOut {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("the show is sold out")
        }
    }

    impl Error for SoldOut {}

    #[derive(Default)]
    pub struct Stock {
        sold_out: AtomicBool,
    }

    impl Stock {
        pub fn sell_out(&self) {
            self.sold_out.store(true, Ordering::SeqCst);
        }
    }

    pub struct Ticket;

    impl Ticket {
        pub fn issue(stock: Arc<Stock>) -> Result<Self, SoldOut> {
            if stock.sold_out.load(Ordering::SeqCst) {
                Err(SoldOut)
            } else {
                Ok(Self)
            }
        }
    }

    pub struct TicketCounter {
        tickets: BoxOfficeTicketProvider,
    }

    impl TicketCounter {
        pub fn new(tickets: BoxOfficeTicketProvider) -> Self {
            Self { tickets }
        }

        pub fn sell(&self) -> Result<Ticket, BuildError> {
            self.tickets.get()
        }
    }

    #[container]
    pub struct BoxOffice {
        #[singleton(build = default)]
        stock: Arc<Stock>,

        #[transient(deps = [stock], fallible = true, build = constructor(issue))]
        ticket: Ticket,

        #[singleton(deps = [ticket])]
        counter: Arc<TicketCounter>,
    }
}
