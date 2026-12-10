//! A public library whose crate warns on every public item without a doc,
//! and on every future that is not `Send`, holding a container whose
//! transients are awaited, itself, through its chain or with a context,
//! none of whose generated items may be reported.
#![warn(missing_docs, clippy::future_not_send)]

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
}
