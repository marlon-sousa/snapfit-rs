//! Transients whose types hold a borrow, written with `'_`, with
//! `'static`, or as a path that leaves the lifetime out, a transient whose
//! type names `Self` in its getter, a transient typed `impl Display` that
//! its factory builds, and transients whose types a `macro_rules!` passes,
//! each built wherever it is needed.

use std::fmt::Display;
use std::marker::PhantomData;

use snapfit::container;

pub struct Report<'a> {
    pub customer: &'a str,
}

impl Report<'_> {
    pub fn new() -> Self {
        Self { customer: "Ada" }
    }
}

impl Default for Report<'_> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Summary<'a> {
    pub report: Report<'a>,
}

impl<'a> Summary<'a> {
    pub fn new(report: Report<'a>) -> Self {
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

#[container]
pub struct Shop {
    #[transient]
    unmarked: Report,
    #[transient(deps = [unmarked])]
    unmarked_summary: Summary,
    #[transient]
    report: Report<'_>,
    #[transient(deps = [report])]
    summary: Summary,
    #[transient(deps = [report])]
    lasting: Summary<'static>,
    #[transient]
    tag: Tag<Self>,
    #[transient(build = factory)]
    greeting: impl Display,
    #[transient(deps = [greeting])]
    card: Card,
}

impl ShopFactories for Shop {
    fn build_greeting(_inputs: ShopGreetingInputs) -> impl Display {
        "Hello"
    }
}

macro_rules! kiosk {
    ($name:ident, $report:ty, $summary:ty) => {
        #[container]
        pub struct $name {
            #[transient]
            report: $report,
            #[transient(deps = [report])]
            summary: $summary,
        }
    };
}

kiosk!(Kiosk, Report<'_>, Summary<'_>);

/// Reads every transient through its getter and its provider.
pub fn read(shop: &Shop, kiosk: &Kiosk) -> usize {
    let _tag: Tag<Shop> = shop.get_tag();
    let _card = shop.get_card();
    let _card = shop.get_card_provider().get();
    let lasting: Summary<'static> = shop.get_lasting();
    shop.get_unmarked_summary().report.customer.len()
        + shop.get_summary().report.customer.len()
        + shop.get_summary_provider().get().report.customer.len()
        + lasting.report.customer.len()
        + kiosk.get_summary().report.customer.len()
        + kiosk.get_summary_provider().get().report.customer.len()
        + shop.get_greeting().to_string().len()
}
