//! A library whose container's module has a trait every type implements,
//! with functions named as those the code snapfit writes calls, and whose
//! container builds a singleton and transients that can fail concurrently,
//! whose code must call none of the trait's functions.

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use snapfit::container;

pub trait Everywhere: Sized {
    fn default() -> Option<Self> {
        None
    }

    fn clone(self) -> Option<Self> {
        None
    }

    fn debug_struct(self) -> Option<Self> {
        None
    }

    fn fail(self) -> Option<Self> {
        None
    }

    fn finish(self) -> Option<Self> {
        None
    }

    fn finish_non_exhaustive(self) -> Option<Self> {
        None
    }

    fn into_build_result(self) -> Option<Self> {
        None
    }

    fn into_future(self) -> Option<Self> {
        None
    }

    fn into_result(self) -> Option<Self> {
        None
    }

    fn pin(self) -> Option<Self> {
        None
    }

    fn remote_handle(self) -> Option<Self> {
        None
    }

    fn shared(self) -> Option<Self> {
        None
    }

    fn stopped(self) -> Option<Self> {
        None
    }

    fn try_unwrap(self) -> Option<Self> {
        None
    }

    fn write_str(self) -> Option<Self> {
        None
    }
}

impl<T> Everywhere for T {}

#[derive(Debug)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the exchange is closed")
    }
}

impl Error for Closed {}

#[derive(Default)]
pub struct Settings;

pub struct Ledger;

impl Ledger {
    pub async fn open(_settings: Arc<Settings>) -> Result<Self, Closed> {
        Ok(Self)
    }
}

pub struct Rate;

impl Rate {
    pub async fn new() -> Result<Self, Closed> {
        Ok(Self)
    }
}

pub struct Booking;

impl Booking {
    pub fn new(_rate: Rate, _other_rate: Rate) -> Self {
        Self
    }
}

pub struct Report;

impl Report {
    pub fn new(_ledger: Arc<Ledger>, _bookings: AgencyBookingProvider) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Agency {
    #[singleton(build = default)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], async = true, fallible = true, build = constructor(open))]
    ledger: Arc<Ledger>,
    #[transient(async = true, fallible = true)]
    rate: Rate,
    #[transient(async = true, fallible = true)]
    other_rate: Rate,
    #[transient(deps = [rate, other_rate])]
    booking: Booking,
    #[transient(async = true, fallible = true, error = Closed)]
    checked_rate: Rate,
    #[transient(async = true, fallible = true, error = Closed)]
    other_checked_rate: Rate,
    #[transient(deps = [checked_rate, other_checked_rate])]
    checked_booking: Booking,
    #[singleton(deps = [ledger, booking])]
    report: Arc<Report>,
}
