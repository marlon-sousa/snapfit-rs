#![deny(warnings)]
//! Chapter 16: a transient payment attempt that receives a fresh idempotency key of its own.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

pub struct PaymentGateway {
    name: String,
}

impl PaymentGateway {
    pub fn new() -> Self {
        Self {
            name: "Northwind Pay".to_string(),
        }
    }
}

impl Default for PaymentGateway {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: key
/// The number the next key takes, counted from 1.
static NEXT_KEY: AtomicU32 = AtomicU32::new(1);

/// Tells the gateway which attempt a request belongs to, so that a request
/// sent twice is charged once.
pub struct IdempotencyKey {
    number: u32,
}

impl IdempotencyKey {
    pub fn next() -> Self {
        Self {
            number: NEXT_KEY.fetch_add(1, Ordering::SeqCst),
        }
    }
}
// ANCHOR_END: key

// ANCHOR: attempt
pub struct PaymentAttempt {
    gateway: Arc<PaymentGateway>,
    key: IdempotencyKey,
}

impl PaymentAttempt {
    pub fn new(gateway: Arc<PaymentGateway>, key: IdempotencyKey) -> Self {
        Self { gateway, key }
    }

    pub fn pay(self, amount: &str) -> String {
        format!(
            "paid {amount} through {} with key #{}",
            self.gateway.name, self.key.number
        )
    }
}
// ANCHOR_END: attempt

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    gateway: Arc<PaymentGateway>,

    #[transient(build = constructor(next))]
    key: IdempotencyKey,

    #[transient(deps = [gateway, key])]
    attempt: PaymentAttempt,
}
// ANCHOR_END: container

// ANCHOR: run
fn main() {
    let shop = ShopContainer::new();
    println!("{}", shop.get_attempt().pay("$12.00"));
    println!("{}", shop.get_attempt().pay("$7.50"));
}
// ANCHOR_END: run
