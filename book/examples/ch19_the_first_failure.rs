#![deny(warnings)]
//! Chapter 19: a concurrent build that fails while another build is running, which finishes before the error is returned.

use snapfit::container;
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

/// Stands in for a trip over the network that takes this long: it waits without holding the thread.
async fn over_the_network(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

pub struct ShopConfig {
    pub payment_account: String,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self {
            payment_account: "acct_closed".to_string(),
        }
    }
}

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: services
pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Result<Self, String> {
        over_the_network(300).await;
        println!("The database is connected.");
        Ok(Self)
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        println!("The database connection is closed.");
    }
}

pub struct StripeGateway;

impl StripeGateway {
    pub async fn sign_in(config: Arc<ShopConfig>) -> Result<Self, String> {
        over_the_network(100).await;
        println!("Stripe refuses the sign-in.");
        Err(format!("the account {} is closed", config.payment_account))
    }
}

pub struct OrderService;

impl OrderService {
    pub fn new(_db: Arc<Database>, _payments: Arc<StripeGateway>) -> Self {
        println!("The order service is ready.");
        Self
    }
}
// ANCHOR_END: services

// ANCHOR: container
#[container(concurrent_build = true, field_defaults(async = true, fallible = true))]
pub struct ShopContainer {
    #[singleton(async = false, fallible = false)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [db, payments], async = false, fallible = false)]
    orders: Arc<OrderService>,
}
// ANCHOR_END: container

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    match ShopContainer::try_new().await {
        Ok(_) => println!("The shop is open."),
        Err(error) => {
            println!("The shop could not open: {error}.");
            if let Some(cause) = error.source() {
                println!("Its own error: {cause}.");
            }
        }
    }
}
// ANCHOR_END: run
