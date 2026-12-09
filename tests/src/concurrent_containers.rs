//! Async containers built concurrently, or one singleton after another,
//! whose builds record when they start and finish, each waiting a number
//! of turns of the one task that builds them.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use snapfit::container;

pub mod defaulted;

thread_local! {
    static EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn record(event: &'static str) {
    EVENTS.with_borrow_mut(|events| events.push(event));
}

/// The events recorded on this thread since the last call, in order.
pub fn take_events() -> Vec<&'static str> {
    EVENTS.with_borrow_mut(std::mem::take)
}

/// Gives the task back once, as a build waiting on a socket would, and is
/// ready when polled again.
#[derive(Default)]
struct Turn {
    taken: bool,
}

impl Future for Turn {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.taken {
            return Poll::Ready(());
        }
        self.taken = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Waits `turns` turns of the task.
async fn wait(turns: usize) {
    for _ in 0..turns {
        Turn::default().await;
    }
}

#[derive(Default)]
pub struct Settings;

pub struct Database;

impl Database {
    pub async fn connect(_settings: Arc<Settings>) -> Self {
        record("database started");
        wait(3).await;
        record("database finished");
        Self
    }
}

pub struct Payments;

impl Payments {
    pub async fn connect(_settings: Arc<Settings>) -> Self {
        record("payments started");
        wait(3).await;
        record("payments finished");
        Self
    }
}

pub struct Checkout;

impl Checkout {
    pub fn new(_database: Arc<Database>, _payments: Arc<Payments>) -> Self {
        record("checkout started");
        Self
    }
}

/// The database and the payments each need the settings alone, and the
/// checkout needs both.
macro_rules! shop {
    ($name:ident, $concurrent_build:literal) => {
        #[container(concurrent_build = $concurrent_build)]
        pub struct $name {
            #[singleton(build = default)]
            settings: Arc<Settings>,
            #[singleton(deps = [settings], async = true, build = constructor(connect))]
            database: Arc<Database>,
            #[singleton(deps = [settings], async = true, build = constructor(connect))]
            payments: Arc<Payments>,
            #[singleton(deps = [database, payments])]
            checkout: Arc<Checkout>,
        }
    };
}

shop!(ConcurrentShop, true);
shop!(SequentialShop, false);

pub struct Ledger;

impl Ledger {
    pub async fn open() -> Self {
        record("ledger started");
        wait(4).await;
        record("ledger finished");
        Self
    }
}

pub struct Cache;

impl Cache {
    pub async fn connect() -> Result<Self, String> {
        record("cache started");
        wait(1).await;
        record("cache failed");
        Err("the cache is offline".to_string())
    }
}

pub struct Report;

impl Report {
    pub fn new(_ledger: Arc<Ledger>) -> Self {
        record("report started");
        Self
    }
}

/// A slow ledger, a cache that fails before the ledger is open, and a
/// report that needs the ledger.
#[container(concurrent_build = true)]
pub struct Office {
    #[singleton(async = true, build = constructor(open))]
    ledger: Arc<Ledger>,
    #[singleton(async = true, fallible = true, build = constructor(connect))]
    cache: Arc<Cache>,
    #[singleton(deps = [ledger])]
    report: Arc<Report>,
}

pub struct Archive;

impl Archive {
    pub async fn open() -> Self {
        record("archive started");
        wait(5).await;
        record("archive finished");
        Self
    }
}

pub struct Inbox;

impl Inbox {
    pub async fn open() -> Self {
        record("inbox started");
        wait(1).await;
        record("inbox finished");
        Self
    }
}

pub struct Notifier;

impl Notifier {
    pub fn new(_inbox: Arc<Inbox>) -> Self {
        record("notifier started");
        Self
    }
}

/// A slow archive, a quick inbox, and a notifier that needs the inbox alone.
#[container(concurrent_build = true)]
pub struct Desk {
    #[singleton(async = true, build = constructor(open))]
    archive: Arc<Archive>,
    #[singleton(async = true, build = constructor(open))]
    inbox: Arc<Inbox>,
    #[singleton(deps = [inbox])]
    notifier: Arc<Notifier>,
}

/// A container with nothing async, which says it builds one after another.
#[container(concurrent_build = false)]
pub struct Counter {
    #[singleton(build = default)]
    settings: Arc<Settings>,
}
