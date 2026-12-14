//! Deprecated containers and singletons, which warn only where the user's
//! own code uses them, and nowhere in what snapfit writes. Deprecated
//! containers: one with a singleton, a transient whose getter names its
//! error and a factory transient; one deprecated under a `cfg_attr` whose
//! condition holds; one written through a macro; one holding a dispatched
//! field; one holding only a transient, and one holding nothing; one with a
//! deprecated singleton too, deriving `Clone` and `Debug`; one with
//! `#[deprecated]` written above `#[container]`; a fallible one, an async
//! one, and async ones built concurrently, fallible or not; one in a
//! private module and one inside a function. Deprecated singletons, read by
//! a singleton and a transient that depend on them: in a sync container,
//! named like the locals snapfit binds or raw, deprecated through a macro,
//! typed as their trait, in a fallible container, in an async one whose
//! async transient and factory with a context read them, and in async ones
//! built concurrently, fallible or not, one read by async transients that
//! name their error.

use std::sync::Arc;

#[derive(Default, Debug)]
pub struct Config;

pub struct Cart(pub Arc<Config>);

impl Cart {
    pub fn new(config: Arc<Config>) -> Self {
        Self(config)
    }

    pub fn drawer(config: Arc<Config>) -> Result<Self, Jammed> {
        Ok(Self(config))
    }

    pub async fn later(config: Arc<Config>) -> Self {
        Self(config)
    }

    pub async fn soon(config: Arc<Config>) -> Self {
        Self(config)
    }

    pub async fn tried(config: Arc<Config>) -> Result<Self, Jammed> {
        Ok(Self(config))
    }

    pub async fn joined(first: Cart, second: Cart) -> Result<Self, Jammed> {
        let _ = second;
        Ok(first)
    }
}

impl Config {
    pub fn checked() -> Result<Self, Jammed> {
        Ok(Self)
    }

    pub async fn loaded() -> Result<Self, Jammed> {
        Ok(Self)
    }

    pub async fn fetched() -> Self {
        Self
    }
}

#[derive(Debug)]
pub struct Jammed;

impl std::fmt::Display for Jammed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the drawer is jammed")
    }
}

impl std::error::Error for Jammed {}

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated = "use Store"]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
    #[transient(deps = [config], build = constructor(drawer), fallible = true, error = Jammed)]
    till: Cart,
    #[transient(deps = [config], build = factory)]
    basket: Cart,
}

#[allow(deprecated)]
impl ShopFactories for Shop {
    fn build_basket(inputs: ShopBasketInputs) -> Cart {
        Cart(inputs.config)
    }
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[cfg_attr(all(), deprecated = "use Store")]
pub struct Kiosk {
    #[singleton]
    config: Arc<Config>,
}

macro_rules! stall {
    ($(#[$meta:meta])*) => {
        #[snapfit::container(field_defaults(leaf_build = default))]
        $(#[$meta])*
        pub struct Stall {
            #[singleton]
            config: Arc<Config>,
        }
    };
}

stall!(#[deprecated = "use Store"]);

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    fn name(&self) -> String;
}

#[derive(Default)]
pub struct Plain;

impl Named for Plain {
    fn name(&self) -> String {
        String::from("plain")
    }
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[static_dispatch_for(Named as Names)]
#[deprecated]
pub struct Boutique {
    #[singleton(implementation = Plain)]
    names: Arc<Names>,
}

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Store {
    #[singleton]
    #[deprecated = "use the cart"]
    pub config: Arc<Config>,
    #[singleton(deps = [config])]
    pub fixed: Arc<Cart>,
    #[transient(deps = [config])]
    pub cart: Cart,
}

#[snapfit::container]
pub struct Checkout {
    #[singleton(build = constructor(checked), fallible = true)]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[singleton(deps = [config])]
    fixed: Arc<Cart>,
}

#[snapfit::container(concurrent_build = true)]
pub struct Warehouse {
    #[singleton(build = constructor(loaded), async = true, fallible = true)]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[singleton(deps = [config], build = constructor(later), async = true)]
    cart: Arc<Cart>,
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[deprecated]
pub struct Trolley {
    #[transient]
    config: Config,
}

#[snapfit::container]
#[deprecated]
pub struct Empty {}

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Counter {
    #[singleton]
    #[deprecated]
    field: Arc<Config>,
    #[singleton]
    #[deprecated]
    container: Arc<Config>,
    #[transient(deps = [field])]
    cart: Cart,
    #[transient(deps = [container], build = constructor(new))]
    other: Cart,
}

#[snapfit::container]
pub struct Depot {
    #[singleton(build = constructor(fetched), async = true)]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[transient(deps = [config], build = constructor(soon), async = true)]
    cart: Cart,
    #[transient(deps = [config], context = &str, build = factory)]
    label: Cart,
}

impl DepotFactories for Depot {
    fn build_label(inputs: DepotLabelInputs<'_>) -> Cart {
        let _ = inputs.context;
        Cart(inputs.config)
    }
}

#[snapfit::container(concurrent_build = true)]
pub struct Yard {
    #[singleton(build = constructor(fetched), async = true)]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[singleton(deps = [config], build = constructor(later), async = true)]
    cart: Arc<Cart>,
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[derive(Clone, Debug)]
#[deprecated = "use Store"]
pub struct Pavilion {
    #[singleton]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[transient(deps = [config], build = constructor(drawer), fallible = true, error = Jammed)]
    till: Cart,
}

#[deprecated = "use Store"]
#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Booth {
    #[singleton]
    config: Arc<Config>,
}

#[snapfit::container(concurrent_build = true)]
pub struct Port {
    #[singleton(build = constructor(loaded), async = true, fallible = true)]
    #[deprecated = "use the cart"]
    config: Arc<Config>,
    #[transient(deps = [config], build = constructor(tried), async = true, fallible = true, error = Jammed)]
    first: Cart,
    #[transient(deps = [config], build = constructor(tried), async = true, fallible = true, error = Jammed)]
    second: Cart,
    #[transient(deps = [first, second], build = constructor(joined), async = true, fallible = true, error = Jammed)]
    both: Cart,
}

macro_rules! shed {
    ($(#[$meta:meta])*) => {
        #[snapfit::container(field_defaults(leaf_build = default))]
        pub struct Shed {
            #[singleton]
            $(#[$meta])*
            config: Arc<Config>,
            #[transient(deps = [config])]
            cart: Cart,
        }
    };
}

shed!(#[deprecated = "use the cart"]);

#[snapfit::container(field_defaults(leaf_build = default))]
#[static_dispatch_for(Named as Labels)]
pub struct Gallery {
    #[singleton(implementation = Plain)]
    #[deprecated]
    labels: Arc<Labels>,
    #[singleton(implementation = Plain)]
    #[deprecated]
    named: Arc<dyn Named>,
}

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Market {
    #[singleton]
    #[deprecated]
    r#type: Arc<Config>,
    #[transient(deps = [r#type])]
    cart: Cart,
}

#[snapfit::container]
#[deprecated]
pub struct Gate {
    #[singleton(build = constructor(checked), fallible = true)]
    config: Arc<Config>,
}

#[snapfit::container]
#[deprecated]
pub struct Quay {
    #[singleton(build = constructor(fetched), async = true)]
    config: Arc<Config>,
}

#[snapfit::container(concurrent_build = true)]
#[deprecated]
pub struct Dock {
    #[singleton(build = constructor(fetched), async = true)]
    config: Arc<Config>,
    #[singleton(deps = [config], build = constructor(later), async = true)]
    cart: Arc<Cart>,
}

#[snapfit::container(concurrent_build = true)]
#[deprecated]
pub struct Lot {
    #[singleton(build = constructor(loaded), async = true, fallible = true)]
    config: Arc<Config>,
    #[transient(deps = [config], build = constructor(tried), async = true, fallible = true, error = Jammed)]
    first: Cart,
    #[transient(deps = [config], build = constructor(tried), async = true, fallible = true, error = Jammed)]
    second: Cart,
    #[transient(deps = [first, second], build = constructor(joined), async = true, fallible = true, error = Jammed)]
    both: Cart,
}

mod back {
    use std::sync::Arc;

    use super::Config;

    #[snapfit::container(field_defaults(leaf_build = default))]
    #[deprecated]
    pub(crate) struct Office {
        #[singleton]
        config: Arc<Config>,
    }
}

/// A container declared inside a function.
pub fn stand() {
    #[snapfit::container(field_defaults(leaf_build = default))]
    #[deprecated]
    struct Stand {
        #[singleton]
        config: Arc<Config>,
    }
}
