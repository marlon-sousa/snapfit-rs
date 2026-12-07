//! A public library whose crate warns on every public item without a doc,
//! holding a container with a transient field, a fallible one, one whose
//! transients can fail, a dispatched type, and a container whose transient
//! a factory singleton receives as its provider, none of whose generated
//! items may be reported.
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

/// An order book built once, which makes orders through their provider.
pub struct OrderBook {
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
    book: Arc<OrderBook>,
}

impl CounterFactories for Counter {
    fn build_book(inputs: CounterBookInputs) -> Arc<OrderBook> {
        Arc::new(OrderBook {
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

/// A session that may fail to open.
pub struct Session;

impl Session {
    /// Opens a session from the settings.
    pub fn open(_config: Config) -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

/// A report built from a session.
pub struct Report;

impl Report {
    /// Builds the report.
    pub fn new(_session: Session) -> Self {
        Self
    }
}

/// A container whose transients can fail, built by `new`.
#[container]
pub struct Desk {
    #[singleton(build = default)]
    config: Config,

    #[transient(deps = [config], fallible = true, build = constructor(open))]
    session: Session,

    #[transient(deps = [session])]
    report: Report,

    #[transient(deps = [session], fallible = true, build = factory)]
    archived: Report,
}

impl DeskFactories for Desk {
    fn build_archived(
        inputs: DeskArchivedInputs,
    ) -> Result<Report, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Report::new(inputs.session))
    }
}
