//! Containers that are not deprecated, whose fields all are, in every
//! shape snapfit builds, and whose getters nobody calls, so that nothing
//! warns: transients typed through a type macro, holding an `impl Trait`,
//! naming `Self`, built by a factory, dispatched statically with a private
//! implementation, by value and in an `Arc`, and naming their error, one
//! handed to a singleton as its provider; the async ones of a concurrent
//! container; and the fields of a container in a private module.

use std::fmt::Display;
use std::marker::PhantomData;
use std::sync::Arc;

use snapfit::container;

#[derive(Default, Debug)]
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
        Self { customer: "" }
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

macro_rules! report_type {
    () => {
        Report<'static>
    };
}

#[derive(Debug)]
pub struct Jammed;

impl Display for Jammed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the drawer is jammed")
    }
}

impl std::error::Error for Jammed {}

pub struct Till;

impl Till {
    pub fn open() -> Result<Self, Jammed> {
        Ok(Self)
    }

    pub async fn open_later() -> Result<Self, Jammed> {
        Ok(Self)
    }

    pub async fn joined(_first: Till, _second: Till) -> Result<Self, Jammed> {
        Ok(Self)
    }
}

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    fn name(&self) -> String;
}

#[derive(Default)]
pub struct Plain;

impl Named for Plain {
    fn name(&self) -> String {
        String::new()
    }
}

#[derive(Default)]
struct Hidden;

impl Named for Hidden {
    fn name(&self) -> String {
        String::new()
    }
}

pub struct Cashier;

impl Cashier {
    pub fn new(_provider: ShopTillProvider) -> Self {
        Self
    }
}

#[container]
#[static_dispatch_for(Named as Names)]
pub struct Shop {
    #[singleton(build = default)]
    #[deprecated = "use the other shop"]
    config: Arc<Config>,
    #[transient(deps = [config])]
    #[deprecated = "use the other shop"]
    report: report_type!(),
    #[transient(deps = [report])]
    #[deprecated = "use the other shop"]
    summary: Summary<'static>,
    #[transient(deps = [config], implementation = Counter)]
    #[deprecated = "use the other shop"]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(deps = [numbers])]
    #[deprecated = "use the other shop"]
    tally: Tally,
    #[transient]
    #[deprecated = "use the other shop"]
    tag: Tag<Self>,
    #[transient(build = factory)]
    #[deprecated = "use the other shop"]
    greeting: impl Display,
    #[transient(deps = [greeting])]
    #[deprecated = "use the other shop"]
    card: Card,
    #[transient(build = constructor(open), fallible = true, error = Jammed)]
    #[deprecated = "use the other shop"]
    till: Till,
    #[transient(implementation = Hidden, build = default)]
    #[deprecated = "use the other shop"]
    names: Names,
    #[transient(implementation = Plain, build = default)]
    #[deprecated = "use the other shop"]
    boxed: Arc<Names>,
    #[singleton(deps = [till])]
    #[deprecated = "use the other shop"]
    holder: Arc<Cashier>,
}

impl ShopFactories for Shop {
    fn build_greeting(_inputs: ShopGreetingInputs) -> impl Display {
        ""
    }
}

#[container(concurrent_build = true)]
pub struct Stall {
    #[singleton(build = constructor(fetched), async = true)]
    #[deprecated]
    config: Arc<Config>,
    #[transient(deps = [config], implementation = Counter)]
    #[deprecated]
    numbers: Arc<dyn Iterator<Item = impl Display> + Send + Sync>,
    #[transient(deps = [numbers], async = true)]
    #[deprecated]
    bill: Bill,
    #[transient(build = constructor(open_later), async = true, fallible = true, error = Jammed)]
    #[deprecated]
    first: Till,
    #[transient(build = constructor(open_later), async = true, fallible = true, error = Jammed)]
    #[deprecated]
    second: Till,
    #[transient(deps = [first, second], build = constructor(joined), async = true, fallible = true, error = Jammed)]
    #[deprecated]
    both: Till,
}

mod private {
    use std::sync::Arc;

    use snapfit::container;

    use super::Config;

    #[container]
    pub(super) struct Backroom {
        #[transient(build = default)]
        #[deprecated]
        cache: Config,
        #[singleton(build = default)]
        #[deprecated]
        config: Arc<Config>,
    }
}
