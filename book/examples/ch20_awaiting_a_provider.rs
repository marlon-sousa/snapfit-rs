#![deny(warnings)]
//! Chapter 20: a sync till that awaits the provider of an async quote in its own async method, and a provider moved into a task.

use snapfit::container;
use std::sync::Arc;
use std::time::Duration;

/// Stands in for a trip over the network: it waits without holding the thread.
async fn over_the_network() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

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

// ANCHOR: till
pub struct Till {
    quotes: ShopContainerQuoteProvider,
}

impl Till {
    pub fn new(quotes: ShopContainerQuoteProvider) -> Self {
        println!("The till is ready.");
        Self { quotes }
    }

    pub async fn price(&self, address: &Address) -> String {
        self.quotes.get(address).await.describe()
    }
}
// ANCHOR_END: till

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    carrier: Arc<Carrier>,

    #[transient(deps = [carrier], context = &Address, async = true, build = factory)]
    quote: ShippingQuote,

    #[singleton(deps = [quote])]
    till: Arc<Till>,
}
// ANCHOR_END: container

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

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new();
    let till = shop.get_till();
    let bruno = Address {
        city: "Braga".to_string(),
        distance_km: 90,
    };
    println!("At the till, Bruno: {}", till.price(&bruno).await);

    in_a_task(&shop).await;
}
// ANCHOR_END: run

// ANCHOR: task
async fn in_a_task(shop: &ShopContainer) {
    let quotes = shop.get_quote_provider();
    let web_order = tokio::spawn(async move {
        let carla = Address {
            city: "Lisbon".to_string(),
            distance_km: 310,
        };
        quotes.get(&carla).await.describe()
    });
    match web_order.await {
        Ok(quote) => println!("Online, Carla: {quote}"),
        Err(error) => println!("The web order's task failed: {error}"),
    }
}
// ANCHOR_END: task
