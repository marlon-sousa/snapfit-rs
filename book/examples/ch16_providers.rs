#![deny(warnings)]
//! Chapter 16: a singleton till that receives the cart's provider, and a provider taken from the container into another thread.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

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

// ANCHOR: till
#[derive(Debug)]
pub struct Till {
    carts: ShopContainerCartProvider,
}

impl Till {
    pub fn new(carts: ShopContainerCartProvider) -> Self {
        Self { carts }
    }

    pub fn serve(&self, customer: &str, items: &[&str]) -> String {
        let mut cart = self.carts.get();
        for item in items {
            cart.add(item);
        }
        format!("{customer}: {}", cart.summary())
    }
}
// ANCHOR_END: till

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config])]
    cart: Cart,

    #[singleton(deps = [cart])]
    till: Arc<Till>,
}
// ANCHOR_END: container

// ANCHOR: run
fn at_the_till(shop: &ShopContainer) {
    let till = shop.get_till();
    println!("{}", till.serve("Ana", &["a teapot", "a tea towel"]));
    println!("{}", till.serve("Bruno", &["a novel"]));
    println!("{till:?}");
}
// ANCHOR_END: run

// ANCHOR: thread
fn on_another_thread(shop: &ShopContainer) {
    let carts = shop.get_cart_provider();
    let web_order = thread::spawn(move || {
        let mut cart = carts.get();
        cart.add("a gift card");
        cart.summary()
    });
    let summary = web_order.join().expect("the web order's thread panicked");
    println!("web order: {summary}");
}
// ANCHOR_END: thread

fn main() {
    let shop = ShopContainer::new();
    at_the_till(&shop);
    on_another_thread(&shop);
}
