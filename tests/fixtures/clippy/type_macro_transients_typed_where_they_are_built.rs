//! Transients whose types, or implementations, are written through type
//! macros, each passed through the container's hidden function: types
//! holding a borrow written with `'_`, a path that leaves its lifetime out,
//! two lifetimes left out, a type naming `Self`, an implementation, a
//! fallible transient, a transient whose name would make the hidden
//! function of another field's `error`, and a container a `macro_rules!`
//! writes, given a type macro as a type.

#![allow(clippy::new_without_default)]

use std::marker::PhantomData;
use std::sync::Arc;

use snapfit::container;

pub struct Report<'a> {
    pub customer: &'a str,
}

impl Report<'_> {
    pub fn new() -> Self {
        Self { customer: "Ada" }
    }
}

pub struct Pair<'a, 'b> {
    pub first: &'a str,
    pub second: &'b str,
}

impl Pair<'_, '_> {
    pub fn new() -> Self {
        Self {
            first: "Ada",
            second: "Grace",
        }
    }
}

pub struct Summary {
    pub letters: usize,
}

impl Summary {
    pub fn new(report: Report<'_>, unmarked: Report<'_>, pair: Pair<'_, '_>) -> Self {
        Self {
            letters: report.customer.len() + unmarked.customer.len() + pair.first.len() + pair.second.len(),
        }
    }
}

pub struct Tag<T>(PhantomData<T>);

impl<T> Tag<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

pub trait Vault {
    fn name(&self) -> &str;
}

pub struct RemoteVault;

impl RemoteVault {
    pub fn new() -> Self {
        Self
    }
}

impl Vault for RemoteVault {
    fn name(&self) -> &str {
        "remote"
    }
}

pub struct Clock;

impl Clock {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

#[derive(Debug)]
pub struct LockError;

impl std::fmt::Display for LockError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the lock failed")
    }
}

impl std::error::Error for LockError {}

pub struct Lock;

impl Lock {
    pub fn new() -> Result<Self, LockError> {
        Ok(Self)
    }
}

macro_rules! report_type {
    () => {
        Report<'_>
    };
}

macro_rules! unmarked_type {
    () => {
        Report
    };
}

macro_rules! pair_type {
    () => {
        Pair<'_, '_>
    };
}

macro_rules! tag_type {
    ($t:ty) => {
        Tag<$t>
    };
}

macro_rules! remote {
    () => {
        RemoteVault
    };
}

macro_rules! clock_type {
    () => {
        Clock
    };
}

#[container]
pub struct Shop {
    #[transient]
    report: report_type!(),
    #[transient]
    unmarked: unmarked_type!(),
    #[transient]
    pair: pair_type!(),
    #[transient(deps = [report, unmarked, pair])]
    summary: Summary,
    #[transient]
    tag: tag_type!(Self),
    #[transient(implementation = remote!())]
    vault: Arc<dyn Vault>,
    #[transient(fallible = true)]
    clock: clock_type!(),
    #[transient(fallible = true, error = LockError)]
    lock: Lock,
    #[transient(fallible = true)]
    error_source_lock: clock_type!(),
}

macro_rules! kiosk {
    ($name:ident, $report:ty) => {
        #[container]
        pub struct $name {
            #[transient]
            report: $report,
            #[transient]
            unmarked: unmarked_type!(),
            #[transient]
            pair: pair_type!(),
            #[transient(deps = [report, unmarked, pair])]
            summary: Summary,
        }
    };
}

kiosk!(Kiosk, report_type!());

/// Reads every transient through its getter and its provider.
pub fn read(shop: &Shop, kiosk: &Kiosk) -> Result<usize, snapfit::BuildError> {
    let _tag: Tag<Shop> = shop.get_tag();
    let _tag: Tag<Shop> = shop.get_tag_provider().get();
    let _clock = shop.try_get_clock()?;
    let _clock = shop.get_clock_provider().get()?;
    let _lock = shop.try_get_lock()?;
    let _clock = shop.try_get_error_source_lock()?;
    Ok(shop.get_summary().letters
        + shop.get_summary_provider().get().letters
        + shop.get_vault().name().len()
        + shop.get_vault_provider().get().name().len()
        + shop.get_pair().second.len()
        + kiosk.get_summary().letters
        + kiosk.get_summary_provider().get().letters)
}
