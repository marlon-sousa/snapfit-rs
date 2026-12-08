#![deny(warnings)]
//! Chapter 17: a quote that names its error type, and a delivery whose getter returns an enum with one variant for it.

use snapfit::container;
use std::error::Error;
use std::fmt;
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

#[derive(Debug)]
pub struct OutsideDeliveryArea {
    pub city: String,
}

impl fmt::Display for OutsideDeliveryArea {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "we don't deliver to {} yet", self.city)
    }
}

impl Error for OutsideDeliveryArea {}

/// How far, in kilometres, the shop delivers.
const DELIVERY_AREA_KM: u32 = 300;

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

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], context = &Address, fallible = true, error = OutsideDeliveryArea, build = factory)]
    quote: ShippingQuote,

    #[transient(deps = [quote], context = &Address)]
    delivery: Delivery,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(
        inputs: ShopContainerQuoteInputs<'_>,
    ) -> Result<ShippingQuote, OutsideDeliveryArea> {
        let address = inputs.context;
        if address.distance_km > DELIVERY_AREA_KM {
            return Err(OutsideDeliveryArea {
                city: address.city.clone(),
            });
        }
        let cents = inputs.config.cents_per_km * address.distance_km;
        Ok(ShippingQuote::new(&address.city, cents))
    }
}
// ANCHOR_END: container

// ANCHOR: run
fn deliver(shop: &ShopContainer, address: &Address) {
    match shop.try_get_delivery(address) {
        Ok(delivery) => println!("{}", delivery.book()),
        Err(ShopContainerDeliveryError::Quote(outside)) => {
            println!("{outside}; offer pickup in the shop instead")
        }
    }
}

fn main() {
    let shop = ShopContainer::new();
    deliver(
        &shop,
        &Address {
            city: "Porto".to_string(),
            distance_km: 40,
        },
    );
    deliver(
        &shop,
        &Address {
            city: "Faro".to_string(),
            distance_km: 550,
        },
    );
}
// ANCHOR_END: run
