//! A public library whose crate warns on every public item without a doc,
//! and on every future that is not `Send`, holding a container whose
//! transients are awaited, itself, through its chain or with a context,
//! one whose type holds an `impl Trait` and names its implementation
//! among them, also joined with another under `concurrent_build`, beside
//! async singletons and a fallible transient that name theirs, and
//! transients whose types hold a type macro, one of which names its
//! implementation, none of whose generated items may be reported.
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

/// A counter that starts over the network.
#[derive(Default)]
pub struct RemoteCounter;

impl RemoteCounter {
    /// Starts counting.
    pub async fn new() -> Self {
        Self
    }
}

impl Iterator for RemoteCounter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }
}

/// A counter whose start the network may refuse.
pub struct GuardedCounter;

impl GuardedCounter {
    /// Starts counting, or fails.
    pub async fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

impl Iterator for GuardedCounter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }
}

/// The time, read over the network.
pub struct Clock;

impl Clock {
    /// Reads the time.
    pub async fn new() -> Self {
        Self
    }
}

/// A receipt, written from the visits and the time.
pub struct Receipt;

impl Receipt {
    /// Writes a receipt.
    pub fn new(_numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>, _clock: Clock) -> Self {
        Self
    }
}

/// A kiosk, which starts what a receipt needs at once.
#[container(concurrent_build = true)]
pub struct Kiosk {
    #[singleton(async = true, implementation = RemoteCounter)]
    total: Arc<dyn Iterator<Item = u32> + Send + Sync>,
    #[singleton(async = true, fallible = true, implementation = GuardedCounter)]
    guarded: Arc<dyn Iterator<Item = u32> + Send + Sync>,
    #[transient(async = true, fallible = true, implementation = GuardedCounter)]
    fresh: Arc<dyn Iterator<Item = u32> + Send + Sync>,
    #[transient(async = true, implementation = RemoteCounter)]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [numbers, clock])]
    receipt: Receipt,
}

macro_rules! count {
    () => {
        u32
    };
}

macro_rules! remote_clock {
    () => {
        Clock
    };
}

/// A bill, added up from the visits and the time.
pub struct Bill;

impl Bill {
    /// Adds up a bill.
    pub async fn new(_numbers: Arc<dyn Iterator<Item = count!()> + Send + Sync>, _clock: remote_clock!()) -> Self {
        Self
    }
}

/// A tally sheet, written from the visits.
pub struct Sheet;

impl Sheet {
    /// Writes a sheet.
    pub fn new(_numbers: Arc<dyn Iterator<Item = u32> + Send + Sync>) -> Self {
        Self
    }
}

/// A stall, whose types come through macros.
#[container(concurrent_build = true)]
pub struct Stall {
    #[transient(implementation = Counter)]
    numbers: Arc<dyn Iterator<Item = count!()> + Send + Sync>,
    #[transient(async = true)]
    clock: remote_clock!(),
    #[transient(async = true, deps = [numbers, clock])]
    bill: Bill,
    #[transient(deps = [numbers])]
    sheet: Sheet,
}
