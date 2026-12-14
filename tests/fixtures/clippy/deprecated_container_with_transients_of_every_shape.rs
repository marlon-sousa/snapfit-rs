//! Deprecated containers, each holding a deprecated singleton, whose
//! transients take every shape snapfit builds where they are needed, none
//! of which may warn: a transient whose type a `macro_rules!` passes, with
//! a dependent of its own; one whose type holds an `impl Trait` and names
//! its implementation, with a dependent; one whose type names `Self`; one
//! typed `impl Display` that its factory builds; an async container whose
//! singleton is fetched, with a type-macro transient and an async
//! transient; and the same built concurrently, with two async transients
//! on one transient that names its implementation.

use std::fmt::Display;
use std::marker::PhantomData;
use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Config;

impl Config {
    pub async fn fetched() -> Self {
        Self
    }
}

pub struct Report<'a> {
    pub customer: &'a str,
}

impl Report<'_> {
    pub fn new(_config: Arc<Config>) -> Self {
        Self { customer: "Ada" }
    }
}

pub struct Summary<'a> {
    pub report: Report<'a>,
}

impl<'a> Summary<'a> {
    pub fn new(report: Report<'a>) -> Self {
        Self { report }
    }

    pub async fn later(report: Report<'a>) -> Self {
        Self { report }
    }
}

pub struct Tag<T>(PhantomData<T>);

impl<T> Tag<T> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Default for Tag<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Card;

impl Card {
    pub fn new(_greeting: impl Display) -> Self {
        Self
    }
}

#[derive(Default)]
pub struct Counter;

impl Counter {
    pub fn new(_config: Arc<Config>) -> Self {
        Self
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }
}

pub struct Tally;

impl Tally {
    pub fn new(_numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>) -> Self {
        Self
    }
}

pub struct Bill;

impl Bill {
    pub async fn new(_numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>) -> Self {
        Self
    }
}

pub struct Clock;

impl Clock {
    pub async fn new(_numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>) -> Self {
        Self
    }
}

macro_rules! report_type {
    () => {
        Report<'static>
    };
}

#[deprecated]
#[container]
pub struct Shop {
    #[deprecated]
    #[singleton(build = default)]
    config: Arc<Config>,
    #[transient(deps = [config])]
    report: report_type!(),
    #[transient(deps = [report])]
    summary: Summary<'static>,
    #[transient(deps = [config], implementation = Counter)]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(deps = [numbers])]
    tally: Tally,
    #[transient]
    tag: Tag<Self>,
    #[transient(build = factory)]
    greeting: impl Display,
    #[transient(deps = [greeting])]
    card: Card,
}

#[allow(deprecated)]
impl ShopFactories for Shop {
    fn build_greeting(_inputs: ShopGreetingInputs) -> impl Display {
        "Hello"
    }
}

#[deprecated]
#[container]
pub struct Kiosk {
    #[deprecated]
    #[singleton(build = constructor(fetched), async = true)]
    config: Arc<Config>,
    #[transient(deps = [config])]
    report: report_type!(),
    #[transient(deps = [report], build = constructor(later), async = true)]
    summary: Summary<'static>,
}

#[deprecated]
#[container(concurrent_build = true)]
pub struct Stall {
    #[deprecated]
    #[singleton(build = constructor(fetched), async = true)]
    config: Arc<Config>,
    #[transient(deps = [config], implementation = Counter)]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(deps = [numbers], async = true)]
    bill: Bill,
    #[transient(deps = [numbers], async = true)]
    clock: Clock,
}
