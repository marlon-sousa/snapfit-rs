//! A public library whose crate warns on every public item without a doc,
//! and on every future that is not `Send`, holding a container whose
//! transients are awaited, itself, through its chain or with a context,
//! one whose type holds an `impl Trait` and names its implementation
//! among them, none of whose generated items may be reported.
#![warn(missing_docs, clippy::future_not_send)]

use std::fmt::Display;
use std::sync::Arc;
use snapfit::container;

/// The settings of the shop.
#[derive(Default)]
pub struct Config;

/// A session, opened over the network.
pub struct Session;

impl Session {
    /// Opens a session.
    pub async fn new(_config: Arc<Config>) -> Self {
        Self
    }
}

/// A report on a session.
pub struct Report;

impl Report {
    /// Writes a report.
    pub fn new(_session: Session) -> Self {
        Self
    }
}

/// The server a caller picks.
pub struct Choice;

/// A connection to the server picked.
pub struct Connection;

impl Connection {
    /// Connects.
    pub async fn new(_session: Session) -> Self {
        Self
    }
}

/// A ticket, which the vault may refuse.
pub struct Ticket;

impl Ticket {
    /// Issues a ticket.
    pub async fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

/// Holds the provider of the session.
pub struct Terminal;

impl Terminal {
    /// Keeps the provider.
    pub fn new(_sessions: ShopSessionProvider) -> Self {
        Self
    }
}

/// Counts the visits.
#[derive(Default)]
pub struct Counter;

impl Counter {
    /// Starts counting.
    pub fn new() -> Self {
        Self
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }
}

/// Adds up what it is given, over the network.
pub struct Tally;

impl Tally {
    /// Adds up.
    pub async fn new(_numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>) -> Self {
        Self
    }
}

/// The shop.
#[container]
pub struct Shop {
    #[singleton(build = default)]
    config: Arc<Config>,
    #[transient(deps = [config], async = true)]
    session: Session,
    #[transient(deps = [session])]
    report: Report,
    #[transient(deps = [session], context = &Choice, async = true)]
    connection: Connection,
    #[transient(async = true, fallible = true)]
    ticket: Ticket,
    #[singleton(deps = [session])]
    terminal: Arc<Terminal>,
    #[transient(implementation = Counter)]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(deps = [numbers], async = true)]
    tally: Tally,
}
