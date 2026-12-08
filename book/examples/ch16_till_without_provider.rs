#![deny(warnings)]
//! Chapter 16: a till that asks for any function making carts, and a factory that hands it one from the cart's provider.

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

// ANCHOR: till
pub struct Till {
    new_cart: Box<dyn Fn() -> Cart + Send + Sync>,
}

impl Till {
    pub fn new(new_cart: impl Fn() -> Cart + Send + Sync + 'static) -> Self {
        Self {
            new_cart: Box::new(new_cart),
        }
    }

    pub fn serve(&self, customer: &str, items: &[&str]) -> String {
        let mut cart = (self.new_cart)();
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

    #[singleton(deps = [cart], build = factory)]
    till: Arc<Till>,
}

impl ShopContainerFactories for ShopContainer {
    fn build_till(inputs: ShopContainerTillInputs) -> Arc<Till> {
        let carts = inputs.cart;
        Arc::new(Till::new(move || carts.get()))
    }
}
// ANCHOR_END: container

// ANCHOR: test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_till_serves_a_cart_made_by_the_test() {
        let config = Arc::new(ShopConfig::new());
        let till = Till::new(move || Cart::new(Arc::clone(&config)));
        assert!(till.serve("Carla", &["a pen"]).ends_with("a pen"));
    }
}
// ANCHOR_END: test

// ANCHOR: run
fn main() {
    let till = ShopContainer::new().get_till();
    println!("{}", till.serve("Ana", &["a teapot"]));
    println!("{}", till.serve("Bruno", &["a novel"]));
}
// ANCHOR_END: run
