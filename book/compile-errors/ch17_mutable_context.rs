//! Chapter 17: a context borrowed with &mut, which the container refuses.

use snapfit::container;

pub struct Address {
    pub city: String,
}

pub struct ShippingQuote;

#[container]
pub struct ShopContainer {
    #[transient(context = &mut Address, build = factory)]
    quote: ShippingQuote,
}

impl ShopContainerFactories for ShopContainer {
    fn build_quote(_inputs: ShopContainerQuoteInputs<'_>) -> ShippingQuote {
        ShippingQuote
    }
}

fn main() {}
