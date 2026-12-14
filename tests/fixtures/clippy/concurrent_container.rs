//! Containers built concurrently, one that cannot fail and one that can,
//! with a transient a singleton receives as its provider, a singleton
//! declared before what it needs, a raw identifier for a field's name, one
//! with a single singleton, and transients whose getters join the async
//! fresh values they receive, with and without a failure to drain, one
//! field passed to two builder setters among them, and an `impl Trait` an
//! async factory builds among them, none of whose generated code may be
//! reported.

use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Settings;

pub struct Database;

impl Database {
    pub async fn connect(_settings: Arc<Settings>) -> Self {
        Self
    }
}

pub struct Cache;

impl Cache {
    pub async fn connect(_settings: Arc<Settings>) -> Result<Self, String> {
        Ok(Self)
    }
}

#[derive(Clone)]
pub struct Cart {
    pub settings: Arc<Settings>,
}

impl Cart {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self { settings }
    }
}

pub struct Checkout;

impl Checkout {
    pub fn new(_database: Arc<Database>, _carts: ShopCartProvider) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton(build = default)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], async = true, build = constructor(connect))]
    database: Arc<Database>,
    #[transient(deps = [settings])]
    cart: Cart,
    #[singleton(deps = [database, cart])]
    checkout: Arc<Checkout>,
}

#[container(concurrent_build = true)]
pub struct Office {
    #[singleton(deps = [settings], async = true, fallible = true, build = constructor(connect))]
    r#cache: Arc<Cache>,
    #[singleton(build = default)]
    settings: Arc<Settings>,
    #[singleton(deps = [settings], async = true, build = constructor(connect))]
    database: Arc<Database>,
}

pub struct Clock;

impl Clock {
    pub async fn new() -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Lone {
    #[singleton(async = true)]
    clock: Arc<Clock>,
}

pub struct Quote;

impl Quote {
    pub async fn new() -> Self {
        Self
    }
}

pub struct Rate;

impl Rate {
    pub async fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

pub struct Offer;

impl Offer {
    pub fn new(_first: Quote, _second: Quote) -> Self {
        Self
    }
}

pub struct Booking;

impl Booking {
    pub fn new(_quote: Quote, _rate: Rate, _settings: Arc<Settings>) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Agency {
    #[singleton(build = default)]
    settings: Arc<Settings>,
    #[transient(async = true)]
    quote: Quote,
    #[transient(async = true)]
    other_quote: Quote,
    #[transient(async = true, fallible = true)]
    rate: Rate,
    #[transient(deps = [quote, other_quote])]
    offer: Offer,
    #[transient(deps = [quote, rate, settings])]
    booking: Booking,
}

#[derive(bon::Builder)]
pub struct Pair {
    pub first: Quote,
    pub second: Quote,
}

#[derive(bon::Builder)]
pub struct RatePair {
    pub first: Rate,
    pub second: Rate,
}

#[container(concurrent_build = true)]
pub struct Exchange {
    #[transient(async = true)]
    quote: Quote,
    #[transient(async = true, fallible = true)]
    rate: Rate,
    #[transient(deps = [first = quote, second = quote], build = builder)]
    pair: Pair,
    #[transient(deps = [first = rate, second = rate], build = builder)]
    rate_pair: RatePair,
}

pub struct Basket;

impl Basket {
    pub fn new(_ranking: impl std::fmt::Display, _quote: Quote) -> Self {
        Self
    }
}

#[container(concurrent_build = true)]
pub struct Market {
    #[transient(build = factory, async = true)]
    ranking: impl std::fmt::Display,
    #[transient(async = true)]
    quote: Quote,
    #[transient(deps = [ranking, quote])]
    basket: Basket,
}

impl MarketFactories for Market {
    async fn build_ranking(_inputs: MarketRankingInputs) -> impl std::fmt::Display {
        1_u32
    }
}
