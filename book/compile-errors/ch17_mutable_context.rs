//! Chapter 17: a context borrowed with &mut, which the container refuses.

use snapfit::container;

pub struct Address {
    pub city: String,
}

pub struct ShippingQuote;

impl ShippingQuote {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct ShopContainer {
    #[transient(context = &mut Address)]
    quote: ShippingQuote,
}

fn main() {}
