//! Containers whose transients receive async fresh values, which their
//! getters build concurrently, or one after another, as the parent's
//! containers build their singletons.

use snapfit::container;

use super::{record, wait};

pub struct Quote;

impl Quote {
    pub async fn new() -> Self {
        record("quote started");
        wait(3).await;
        record("quote finished");
        Self
    }
}

pub struct Stock;

impl Stock {
    pub async fn new() -> Self {
        record("stock started");
        wait(3).await;
        record("stock finished");
        Self
    }
}

pub struct Offer;

impl Offer {
    pub fn new(_quote: Quote, _stock: Stock) -> Self {
        record("offer started");
        Self
    }
}

/// An offer, built for each caller from a fresh quote and a fresh stock
/// count, each waiting on the network.
macro_rules! market {
    ($name:ident, $concurrent_build:literal) => {
        #[container(concurrent_build = $concurrent_build)]
        pub struct $name {
            #[transient(async = true)]
            quote: Quote,
            #[transient(async = true)]
            stock: Stock,
            #[transient(deps = [quote, stock])]
            offer: Offer,
        }
    };
}

market!(ConcurrentMarket, true);
market!(SequentialMarket, false);

pub struct Ledger;

impl Ledger {
    pub async fn open() -> Self {
        record("ledger started");
        wait(4).await;
        record("ledger finished");
        Self
    }
}

pub struct Summary;

impl Summary {
    pub fn new(_ledger: Ledger) -> Self {
        record("summary started");
        Self
    }
}

pub struct Rate;

impl Rate {
    pub async fn fetch() -> Result<Self, String> {
        record("rate started");
        wait(1).await;
        record("rate failed");
        Err("the rate service is offline".to_string())
    }
}

pub struct Booking;

impl Booking {
    pub fn new(_summary: Summary, _rate: Rate) -> Self {
        record("booking started");
        Self
    }
}

/// A booking, built for each caller from a summary of a slow ledger and a
/// rate that fails before the ledger is open.
#[container(concurrent_build = true)]
pub struct Agency {
    #[transient(async = true, build = constructor(open))]
    ledger: Ledger,
    #[transient(deps = [ledger])]
    summary: Summary,
    #[transient(async = true, fallible = true, build = constructor(fetch))]
    rate: Rate,
    #[transient(deps = [summary, rate])]
    booking: Booking,
}
