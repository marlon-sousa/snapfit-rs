#![deny(warnings)]
//! Chapter 16: a `#[transient]` cart, built afresh by every `get_cart()`, and a transient that receives a fresh cart.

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

/// The number the next cart takes, counted from 1.
static NEXT_CART: AtomicU32 = AtomicU32::new(1);

// ANCHOR: cart
pub struct Cart {
    number: u32,
    items: Vec<String>,
    config: Arc<ShopConfig>,
}
// ANCHOR_END: cart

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

// ANCHOR: run_checkout
fn two_checkouts(shop: &ShopContainer) {
    println!("{}", shop.get_checkout().buy("a map"));
    println!("{}", shop.get_checkout().buy("a candle"));
}
// ANCHOR_END: run_checkout

fn main() {
    let shop = ShopContainer::new();
    two_customers(&shop);
    two_checkouts(&shop);
}
