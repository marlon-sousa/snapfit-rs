#![deny(warnings)]
//! Chapter 20: a shipping quote the carrier is asked for on every get, by an async factory, and a delivery made async by its quote.

use snapfit::container;
use std::sync::Arc;
use std::time::Duration;

/// Stands in for a trip over the network: it waits without holding the thread.
async fn over_the_network() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

// ANCHOR: carrier
pub struct Carrier {
    cents_per_km: u32,
}

impl Carrier {
    pub fn new() -> Self {
        Self { cents_per_km: 15 }
    }

    pub async fn price(&self, city: &str, distance_km: u32) -> u32 {
        println!("Asking the carrier about {city}...");
        over_the_network().await;
        self.cents_per_km * distance_km
    }
}
// ANCHOR_END: carrier

impl Default for Carrier {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Address {
    pub city: String,
    pub distance_km: u32,
}

pub struct ShippingQuote {
    city: String,
    cents: u32,
}

impl ShippingQuote {
    pub fn new(city: &str, cents: u32) -> Self {
        Self {
            city: city.to_string(),
            cents,
        }
    }

    pub fn describe(&self) -> String {
        format!("shipping to {}: {} cents", self.city, self.cents)
    }
}

// ANCHOR: delivery
pub struct Delivery {
    quote: ShippingQuote,
}

impl Delivery {
    pub fn new(quote: ShippingQuote) -> Self {
        Self { quote }
    }

    pub fn describe(&self) -> String {
        format!("a delivery is booked, {}", self.quote.describe())
    }
}
// ANCHOR_END: delivery

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,
}
// ANCHOR_END: container

// ANCHOR: factory
impl ShopContainerFactories for ShopContainer {
    async fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs
            .carrier
            .price(&address.city, address.distance_km)
            .await;
        ShippingQuote::new(&address.city, cents)
    }
}
// ANCHOR_END: factory

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };

    println!("Ana: {}", shop.get_quote(&ana).await.describe());
    println!("Ana: {}", shop.get_delivery(&ana).await.describe());
}
// ANCHOR_END: run
