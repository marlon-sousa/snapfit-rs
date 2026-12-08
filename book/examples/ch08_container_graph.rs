#![deny(warnings)]
//! Chapter 8: reading the container reveals the full dependency graph regardless of field order.

use snapfit::container;
use std::sync::Arc;

pub struct ShopConfig {
    pub region: &'static str,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self { region: "eu-west" }
    }
}

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Database {
    config: Arc<ShopConfig>,
}

impl Database {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self { config }
    }

    pub fn region(&self) -> &'static str {
        self.config.region
    }
}

pub struct PaymentClient {
    config: Arc<ShopConfig>,
}

impl PaymentClient {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self { config }
    }

    pub fn charge(&self, cents: u64) -> String {
        format!("charged {cents} cents in {}", self.config.region)
    }
}

pub struct OrderRepository {
    db: Arc<Database>,
}

impl OrderRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn save(&self, order_id: u32) -> String {
        format!("saved order #{order_id} in {}", self.db.region())
    }
}

pub struct CheckoutHandler {
    repo: Arc<OrderRepository>,
    payments: Arc<PaymentClient>,
}

impl CheckoutHandler {
    pub fn new(repo: Arc<OrderRepository>, payments: Arc<PaymentClient>) -> Self {
        Self { repo, payments }
    }

    pub fn handle(&self, order_id: u32, cents: u64) -> String {
        format!(
            "{} | {}",
            self.payments.charge(cents),
            self.repo.save(order_id)
        )
    }
}

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton(deps = [repo, payments])]
    checkout: Arc<CheckoutHandler>,

    #[singleton(deps = [db])]
    repo: Arc<OrderRepository>,

    #[singleton(deps = [config])]
    payments: Arc<PaymentClient>,

    #[singleton(deps = [config])]
    db: Arc<Database>,

    #[singleton]
    config: Arc<ShopConfig>,
}
// ANCHOR_END: container

// ANCHOR: run
fn main() {
    let container = ShopContainer::new();
    let checkout = container.get_checkout();
    println!("{}", checkout.handle(1042, 2999));
}
// ANCHOR_END: run
