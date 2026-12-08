#![deny(warnings)]
//! Chapter 16: a cart declared as a singleton is built once, so every customer gets a copy of it, with the same number.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

// ANCHOR: config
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
// ANCHOR_END: config

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: cart
/// The number the next cart takes, counted from 1.
static NEXT_CART: AtomicU32 = AtomicU32::new(1);

#[derive(Clone)]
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
// ANCHOR_END: cart

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config])]
    cart: Cart,
}
// ANCHOR_END: container

// ANCHOR: run
fn main() {
    let shop = ShopContainer::new();

    let mut ana = shop.get_cart();
    ana.add("a teapot");
    let mut bruno = shop.get_cart();
    bruno.add("a novel");

    println!("Ana: {}", ana.summary());
    println!("Bruno: {}", bruno.summary());
}
// ANCHOR_END: run
