//! A library with no implicit prelude, so that no trait is in scope for the
//! code snapfit writes. Its containers build singletons and transients
//! concurrently, with and without a failure, a trait object, values of a
//! builder, a sync and an async factory, from an owned and a borrowed
//! context, a deprecated singleton, and providers. Others are a deprecated
//! container with transients of a type macro, an `impl Trait` and typed
//! errors, an async container built in sequence, and a dispatched trait.
#![no_implicit_prelude]

use ::snapfit::{container, static_dispatch};
use ::std::error::Error;
use ::std::fmt;
use ::std::result::Result::{self, Ok};
use ::std::sync::Arc;

#[derive(Debug)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the exchange is closed")
    }
}

impl Error for Closed {}

#[derive(::std::default::Default)]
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

pub trait Reader {
    fn read(&self) -> u8;
}

pub struct Disk;

impl Disk {
    pub fn open() -> Result<Self, Closed> {
        Ok(Self)
    }
}

impl Reader for Disk {
    fn read(&self) -> u8 {
        0
    }
}

pub struct Desk;

impl Desk {
    pub fn new(_reader: Arc<dyn Reader>) -> Self {
        Self
    }
}

pub struct Visit {
    pub seat: u8,
    pub desk: Arc<Desk>,
}

pub struct Loan {
    pub title: &'static str,
}

pub struct Shelf;

pub struct ShelfBuilder;

impl Shelf {
    pub fn builder() -> ShelfBuilder {
        ShelfBuilder
    }
}

impl ShelfBuilder {
    pub fn desk(self, _desk: Arc<Desk>) -> Self {
        self
    }

    pub fn build(self) -> Shelf {
        Shelf
    }
}

#[container]
pub struct Library {
    #[singleton(implementation = Disk, fallible = true, build = constructor(open))]
    reader: Arc<dyn Reader>,
    #[singleton(deps = [reader])]
    desk: Arc<Desk>,
    #[transient(deps = [desk], context = u8, build = factory)]
    visit: Visit,
    #[transient(context = &Loan, build = factory)]
    title: &'static str,
    #[singleton(deps = [desk], build = builder)]
    shelf: Arc<Shelf>,
    #[deprecated]
    #[singleton(build = default)]
    settings: Arc<Settings>,
}

impl LibraryFactories for Library {
    fn build_visit(inputs: LibraryVisitInputs) -> Visit {
        Visit {
            seat: inputs.context,
            desk: inputs.desk,
        }
    }

    fn build_title(inputs: LibraryTitleInputs<'_>) -> &'static str {
        inputs.context.title
    }
}

pub struct Clock;

impl Clock {
    pub async fn new(_settings: Arc<Settings>) -> Self {
        Self
    }
}

pub struct Tour;

impl Tour {
    pub fn new(_clock: Clock, _other_clock: Clock) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Museum {
    #[singleton(async = true, build = factory)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], async = true)]
    main_clock: Arc<Clock>,
    #[transient(deps = [settings], async = true)]
    clock: Clock,
    #[transient(deps = [settings], async = true)]
    other_clock: Clock,
    #[transient(deps = [clock, other_clock])]
    tour: Tour,
}

impl MuseumFactories for Museum {
    async fn build_settings(_inputs: MuseumSettingsInputs) -> Arc<Settings> {
        Arc::new(Settings)
    }
}

#[static_dispatch]
pub trait Lender {
    type Item;

    fn lend(&self) -> Self::Item;
}

pub struct Card;

impl Card {
    pub fn new() -> Result<Self, Closed> {
        Ok(Self)
    }
}

pub struct Member;

impl Member {
    pub fn new(_card: Card, _settings: Arc<Settings>) -> Result<Self, Closed> {
        Ok(Self)
    }
}

pub struct Badge;

pub struct BadgeBuilder;

impl Badge {
    pub fn builder() -> BadgeBuilder {
        BadgeBuilder
    }
}

impl BadgeBuilder {
    pub fn card(self, _card: Card) -> Self {
        self
    }

    pub fn build(self) -> Result<Badge, Closed> {
        Ok(Badge)
    }
}

macro_rules! settings_type {
    () => {
        Settings
    };
}

#[deprecated]
#[container(field_defaults(fallible = true))]
pub struct Club {
    #[singleton(fallible = false, build = default)]
    settings: Arc<Settings>,
    #[transient(error = Closed)]
    card: Card,
    #[transient(deps = [card, settings], error = Closed)]
    member: Member,
    #[transient(deps = [card], error = Closed, build = builder)]
    badge: Badge,
    #[transient(fallible = false, build = default)]
    through_a_macro: settings_type!(),
    #[transient(fallible = false, context = u8, build = factory)]
    ranking: impl ::std::marker::Copy,
}

#[allow(deprecated)]
impl ClubFactories for Club {
    fn build_ranking(inputs: ClubRankingInputs) -> impl ::std::marker::Copy {
        inputs.context
    }
}

#[container(field_defaults(async = true, fallible = true))]
pub struct Sequence {
    #[singleton(async = false, fallible = false, build = default)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], build = constructor(open))]
    ledger: Arc<Ledger>,
}
