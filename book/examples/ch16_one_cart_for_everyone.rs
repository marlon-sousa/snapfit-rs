#![deny(warnings)]
//! Chapter 16: a cart declared as a singleton is built once, so every customer gets the same cart.

use snapfit::container;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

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

pub struct Cart {
    number: u32,
    items: Mutex<Vec<String>>,
    config: Arc<ShopConfig>,
}

impl Cart {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self {
            number: NEXT_CART.fetch_add(1, Ordering::SeqCst),
            items: Mutex::new(Vec::new()),
            config,
        }
    }

    /// Everyone who holds this cart adds to the same list, so a lock keeps
    /// two additions from overlapping.
    pub fn add(&self, item: &str) {
        self.items
            .lock()
            .expect("no one panicked while adding to the cart")
            .push(item.to_string());
    }

    pub fn summary(&self) -> String {
        format!(
            "cart #{} at {}: {}",
            self.number,
            self.config.store_name,
            self.items
                .lock()
                .expect("no one panicked while adding to the cart")
                .join(", ")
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
    cart: Arc<Cart>,
}
// ANCHOR_END: container

// ANCHOR: run
fn main() {
    let shop = ShopContainer::new();

    let ana = shop.get_cart();
    ana.add("a teapot");
    let bruno = shop.get_cart();
    bruno.add("a novel");

    println!("Ana: {}", ana.summary());
    println!("Bruno: {}", bruno.summary());
    println!("the same cart: {}", Arc::ptr_eq(&ana, &bruno));
}
// ANCHOR_END: run
