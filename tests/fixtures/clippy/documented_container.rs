//! A public library whose crate warns on every public item without a doc,
//! holding a container with a transient field, a fallible one, a
//! dispatched type and a transient with its provider, none of whose
//! generated items may be reported.
#![warn(missing_docs)]

use std::sync::Arc;
use snapfit::container;

/// Where orders are read from.
#[snapfit::static_dispatch]
pub trait Database {
    /// The source an order is read from.
    fn source(&self) -> &'static str;
}

/// The database of production.
#[derive(Default)]
pub struct MySql;

impl Database for MySql {
    fn source(&self) -> &'static str {
        "mysql"
    }
}

/// The settings of the shop.
#[derive(Default, Clone)]
pub struct Config;

/// Settings that may fail to load.
#[derive(Clone)]
pub struct Loaded;

impl Loaded {
    /// Loads the settings.
    pub fn load() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

/// The shop's container.
#[container]
#[static_dispatch_for(Database as Db)]
pub struct Shop {
    #[singleton(build = default)]
    config: Config,

    #[singleton(implementation = MySql, build = default)]
    db: Arc<Db>,

    #[transient(deps = [config])]
    ticket: Ticket,
}

/// A ticket made afresh for every reader.
pub struct Ticket;

impl Ticket {
    /// Makes a ticket from the shop's settings.
    pub fn new(_config: Config) -> Self {
        Self
    }
}

/// A short-lived order, made afresh for every reader.
pub struct Order {
    /// The settings it was made with.
    pub config: Config,
}

impl Order {
    /// Makes an order with the shop's settings.
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

/// A desk built once, which makes orders through their provider.
pub struct Desk {
    /// The provider of the orders it takes.
    pub orders: CounterOrderProvider,
}

/// A container whose transient is handed to a singleton, built by a
/// factory, as its provider.
#[container]
pub struct Counter {
    #[singleton(build = default)]
    config: Config,

    #[transient(deps = [config])]
    order: Order,

    #[singleton(deps = [order], build = factory)]
    desk: Arc<Desk>,
}

impl CounterFactories for Counter {
    fn build_desk(inputs: CounterDeskInputs) -> Arc<Desk> {
        Arc::new(Desk {
            orders: inputs.order,
        })
    }
}

/// A container one of whose fields can fail.
#[container]
pub struct Loader {
    #[singleton(fallible = true, build = constructor(load))]
    loaded: Loaded,
}
