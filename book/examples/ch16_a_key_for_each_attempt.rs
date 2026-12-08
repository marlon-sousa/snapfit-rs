#![deny(warnings)]
//! Chapter 16: a transient payment attempt that receives a fresh idempotency key of its own.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

pub struct StripeGateway {
    name: String,
}

impl StripeGateway {
    pub fn new() -> Self {
        Self {
            name: "Stripe".to_string(),
        }
    }
}

impl Default for StripeGateway {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: key
/// The number the next key takes, counted from 1.
static NEXT_KEY: AtomicU32 = AtomicU32::new(1);

/// Tells the gateway which attempt a request belongs to, so that a request
/// sent twice is charged once. A real key is a random value, such as a UUID;
/// this one counts from 1, so that the book's output is the same on every run.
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
    gateway: Arc<StripeGateway>,
    key: IdempotencyKey,
}

impl PaymentAttempt {
    pub fn new(gateway: Arc<StripeGateway>, key: IdempotencyKey) -> Self {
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
    gateway: Arc<StripeGateway>,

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
