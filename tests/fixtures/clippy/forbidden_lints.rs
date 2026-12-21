//! A crate that forbids the lints snapfit's generated items could trip,
//! holding containers whose own names pass them: a field that names its
//! error, a singleton, a transient and a factory transient named with a
//! leading underscore, a container whose name ends with an underscore, so
//! that the provider, error enum, factories trait and inputs struct named
//! after it hold one inside, and which is deprecated only when a
//! `cfg_attr`'s condition holds, which here it does not, singletons no
//! getter is called for in a private module and in a container written
//! through a macro, a container named with a leading underscore in that
//! module, deprecated only under such a `cfg_attr`, a deprecated transient,
//! whose attribute is dropped, so that calling its getter does not warn,
//! transients typed through a type macro, one no getter is called for and
//! one deprecated, and a field of a dispatched trait with a supertrait and a method
//! deprecated only under such a `cfg_attr` too.

#![forbid(dead_code, non_snake_case, non_camel_case_types, deprecated)]

use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Base {
    fn base(&self) -> u8 {
        0
    }
}

#[snapfit::static_dispatch]
pub trait Named: Send + Sync + Base {
    fn name(&self) -> String;

    #[cfg_attr(any(), deprecated = "never in this build")]
    fn nickname(&self) -> String {
        self.name()
    }
}

#[derive(Clone)]
pub struct Plain;

impl Plain {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}

impl Base for Plain {}

impl Named for Plain {
    fn name(&self) -> String {
        String::from("plain")
    }
}

#[derive(Debug)]
pub struct Closed;

impl std::fmt::Display for Closed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the shop is closed")
    }
}

impl std::error::Error for Closed {}

#[derive(Default)]
pub struct Config;

pub struct Session;

impl Session {
    pub fn new(_config: Arc<Config>) -> Result<Self, Closed> {
        Ok(Self)
    }
}

#[derive(Default)]
pub struct Cache;

#[derive(Default)]
pub struct Bag;

macro_rules! plain_type {
    () => {
        Plain
    };
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[static_dispatch_for(Named as Names)]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,

    #[singleton(implementation = Plain)]
    names: Arc<Names>,

    #[transient(deps = [config], fallible = true, error = Closed)]
    session: Session,

    #[singleton]
    _settings: Arc<Config>,

    #[transient]
    _cache: Cache,

    #[transient(build = factory)]
    _bag: Bag,

    #[transient(build = constructor(new))]
    _plain: plain_type!(),
}

impl ShopFactories for Shop {
    fn build__bag(_inputs: ShopBagInputs) -> Bag {
        Bag
    }
}

#[snapfit::container(field_defaults(leaf_build = default))]
#[cfg_attr(any(), deprecated = "never in this build")]
pub struct Till_ {
    #[singleton]
    config: Arc<Config>,

    #[transient(deps = [config], fallible = true, error = Closed, build = constructor(new))]
    session: Session,

    #[transient(build = factory)]
    bag: Bag,
}

impl Till_Factories for Till_ {
    fn build_bag(_inputs: Till_BagInputs) -> Bag {
        Bag
    }
}

mod private {
    use std::sync::Arc;

    use super::{Cache, Config};

    #[snapfit::container(field_defaults(leaf_build = default))]
    #[cfg_attr(any(), deprecated = "never in this build")]
    pub(super) struct _Shop {
        #[singleton]
        config: Arc<Config>,
    }

    #[snapfit::container(field_defaults(leaf_build = default))]
    pub(super) struct Stockroom {
        #[singleton]
        config: Arc<Config>,

        #[singleton]
        _spare: Arc<Config>,

        #[transient]
        cache: Cache,
    }
}

macro_rules! counter {
    ($name:ident, $field:ident) => {
        #[snapfit::container(field_defaults(leaf_build = default))]
        struct $name {
            #[singleton]
            $field: Arc<Config>,

            #[transient]
            cache: Cache,
        }
    };
}

counter!(Counter, _till);

#[snapfit::container(field_defaults(leaf_build = default))]
pub struct Pantry {
    #[singleton]
    config: Arc<Config>,

    #[transient]
    #[deprecated = "use the basket"]
    cache: Cache,

    #[transient(build = constructor(new))]
    #[deprecated = "use the basket"]
    plain: plain_type!(),
}

/// Opens a session, after building the containers whose getters nobody calls.
pub fn open() -> bool {
    let _stockroom = private::Stockroom::new();
    let _counter = Counter::new();
    let _till = Till_::new();
    let _cache = Pantry::new().get_cache();
    let _plain = Pantry::new().get_plain();
    Shop::new().try_get_session().is_ok()
}
