#![deny(warnings)]
//! Chapter 17: a delivery that passes its address on to the quote it needs, and a till that asks the quote's provider for any address.

use snapfit::container;
use std::sync::Arc;

pub struct ShopConfig {
    pub cents_per_km: u32,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self { cents_per_km: 15 }
    }
}

impl Default for ShopConfig {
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

    pub fn book(&self) -> String {
        format!("booked, {}", self.quote.describe())
    }
}
// ANCHOR_END: delivery

// ANCHOR: till
pub struct Till {
    quotes: ShopContainerQuoteProvider,
}

impl Till {
    pub fn new(quotes: ShopContainerQuoteProvider) -> Self {
        Self { quotes }
    }

    pub fn price(&self, customer: &str, address: &Address) -> String {
        format!("{customer}: {}", self.quotes.get(address).describe())
    }
}
// ANCHOR_END: till

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,

    #[singleton(deps = [quote])]
    till: Arc<Till>,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs.config.cents_per_km * address.distance_km;
        ShippingQuote::new(&address.city, cents)
    }
}
// ANCHOR_END: container

// ANCHOR: run_delivery
fn deliver(shop: &ShopContainer, ana: &Address) {
    println!("{}", shop.get_delivery(ana).book());
}
// ANCHOR_END: run_delivery

// ANCHOR: run_till
fn at_the_till(shop: &ShopContainer, ana: &Address, bruno: &Address) {
    let till = shop.get_till();
    println!("{}", till.price("Ana", ana));
    println!("{}", till.price("Bruno", bruno));
}
// ANCHOR_END: run_till

fn main() {
    let shop = ShopContainer::new();
    let ana = Address {
        city: "Porto".to_string(),
        distance_km: 40,
    };
    let bruno = Address {
        city: "Braga".to_string(),
        distance_km: 90,
    };
    deliver(&shop, &ana);
    at_the_till(&shop, &ana, &bruno);
}
