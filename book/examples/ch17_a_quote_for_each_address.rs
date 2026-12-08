#![deny(warnings)]
//! Chapter 17: a shipping quote built for the address its getter is given, by a factory that receives it.

use snapfit::container;
use std::sync::Arc;

// ANCHOR: config
pub struct ShopConfig {
    pub cents_per_km: u32,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self { cents_per_km: 15 }
    }
}
// ANCHOR_END: config

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: address
pub struct Address {
    pub city: String,
    pub distance_km: u32,
}
// ANCHOR_END: address

// ANCHOR: quote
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
// ANCHOR_END: quote

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, build = factory)]
    quote: ShippingQuote,
}
// ANCHOR_END: container

// ANCHOR: factory
impl ShopContainerFactories for ShopContainer {
    fn build_quote(inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        let address = inputs.context;
        let cents = inputs.config.cents_per_km * address.distance_km;
        ShippingQuote::new(&address.city, cents)
    }
}
// ANCHOR_END: factory

// ANCHOR: run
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

    println!("Ana: {}", shop.get_quote(&ana).describe());
    println!("Bruno: {}", shop.get_quote(&bruno).describe());
    println!("Ana again: {}", shop.get_quote(&ana).describe());
}
// ANCHOR_END: run
