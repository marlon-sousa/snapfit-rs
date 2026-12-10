#![deny(warnings)]
//! Chapter 20: a delivery whose quote and insurance are fresh async values, asked for together under `concurrent_build = true`.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

// ANCHOR: network
/// How many trips have started since the delivery was asked for.
static TRIPS_STARTED: AtomicUsize = AtomicUsize::new(0);
/// Whether, when the first trip ended, both had already started.
static BOTH_UNDER_WAY: AtomicBool = AtomicBool::new(false);
/// Whether a trip has ended since the delivery was asked for.
static ONE_ENDED: AtomicBool = AtomicBool::new(false);

/// Stands in for a trip over the network that takes this long: it waits without holding the thread,
/// and notes whether both trips were under way when the first one ended.
async fn over_the_network(milliseconds: u64) {
    TRIPS_STARTED.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    if !ONE_ENDED.swap(true, Ordering::SeqCst) {
        BOTH_UNDER_WAY.store(TRIPS_STARTED.load(Ordering::SeqCst) == 2, Ordering::SeqCst);
    }
}
// ANCHOR_END: network

#[derive(Default)]
pub struct Carrier;

impl Carrier {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Default)]
pub struct Insurer;

impl Insurer {
    pub fn new() -> Self {
        Self
    }
}

pub struct Address {
    pub city: String,
    pub distance_km: u32,
}

// ANCHOR: values
pub struct ShippingQuote {
    cents: u32,
}

impl ShippingQuote {
    pub async fn ask(_carrier: Arc<Carrier>, address: &Address) -> Self {
        over_the_network(200).await;
        Self {
            cents: 15 * address.distance_km,
        }
    }
}

pub struct Insurance {
    cents: u32,
}

impl Insurance {
    pub async fn ask(_insurer: Arc<Insurer>, address: &Address) -> Self {
        over_the_network(100).await;
        Self {
            cents: 2 * address.distance_km,
        }
    }
}

pub struct Delivery {
    quote: ShippingQuote,
    insurance: Insurance,
}

impl Delivery {
    pub fn new(quote: ShippingQuote, insurance: Insurance) -> Self {
        Self { quote, insurance }
    }

    pub fn total_cents(&self) -> u32 {
        self.quote.cents + self.insurance.cents
    }
}
// ANCHOR_END: values

// ANCHOR: container
#[container(concurrent_build = true)]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[singleton]
    insurer: Arc<Insurer>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [insurer], context = &Address, async = true, build = factory)]
    insurance: Insurance,

    #[transient(deps = [quote, insurance], context = &Address)]
    delivery: Delivery,
}
// ANCHOR_END: container

impl ShopContainerFactories for ShopContainer {
    async fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        ShippingQuote::ask(inputs.carrier, inputs.context).await
    }

    async fn build_insurance(inputs: ShopContainerInsuranceInputs<'_>) -> Insurance {
        Insurance::ask(inputs.insurer, inputs.context).await
    }
}

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };

    let delivery = shop.get_delivery(&ana).await;
    println!(
        "A delivery to {} costs {} cents.",
        ana.city,
        delivery.total_cents()
    );
    println!(
        "The quote and the insurance were both under way before the first one ended: {}.",
        BOTH_UNDER_WAY.load(Ordering::SeqCst)
    );
}
// ANCHOR_END: run
