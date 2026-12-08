#![deny(warnings)]
//! Chapter 16: a `#[transient]` cart, built afresh by every `get_cart()`.

use snapfit::container;
use std::mem::size_of;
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

// ANCHOR: cart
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

    pub fn config(&self) -> &Arc<ShopConfig> {
        &self.config
    }
}
// ANCHOR_END: cart

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config])]
    cart: Cart,
}
// ANCHOR_END: container

// ANCHOR: run
fn two_customers(shop: &ShopContainer) {
    let mut ana = shop.get_cart();
    ana.add("a teapot");
    let mut bruno = shop.get_cart();
    bruno.add("a novel");

    println!("Ana: {}", ana.summary());
    println!("Bruno: {}", bruno.summary());
    println!(
        "both carts share one configuration: {}",
        Arc::ptr_eq(ana.config(), bruno.config())
    );
    println!(
        "the container holds only the configuration: {}",
        size_of::<ShopContainer>() == size_of::<Arc<ShopConfig>>()
    );
}
// ANCHOR_END: run

fn main() {
    let shop = ShopContainer::new();
    two_customers(&shop);
}
