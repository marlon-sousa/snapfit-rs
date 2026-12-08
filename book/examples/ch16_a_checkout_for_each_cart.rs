#![deny(warnings)]
//! Chapter 16: a transient checkout that receives a fresh cart of its own.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

pub struct ShopConfig {
    pub store_name: String,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self {
            store_name: "Northwind Books".to_string(),
        }
    }
}

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// The number the next cart takes, counted from 1.
static NEXT_CART: AtomicU32 = AtomicU32::new(1);

pub struct Cart {
    number: u32,
    items: Vec<String>,
    config: Arc<ShopConfig>,
}

impl Cart {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self {
            number: NEXT_CART.fetch_add(1, Ordering::SeqCst),
            items: Vec::new(),
            config,
        }
    }

    pub fn add(&mut self, item: &str) {
        self.items.push(item.to_string());
    }

    pub fn summary(&self) -> String {
        format!(
            "cart #{} at {}: {}",
            self.number,
            self.config.store_name,
            self.items.join(", ")
        )
    }
}

// ANCHOR: checkout
pub struct Checkout {
    cart: Cart,
}

impl Checkout {
    pub fn new(cart: Cart) -> Self {
        Self { cart }
    }

    pub fn buy(mut self, item: &str) -> String {
        self.cart.add(item);
        format!("paid for {}", self.cart.summary())
    }
}
// ANCHOR_END: checkout

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config])]
    cart: Cart,

    #[transient(deps = [cart])]
    checkout: Checkout,
}
// ANCHOR_END: container

// ANCHOR: run
fn main() {
    let shop = ShopContainer::new();
    println!("{}", shop.get_checkout().buy("a map"));
    println!("{}", shop.get_checkout().buy("a candle"));
}
// ANCHOR_END: run
