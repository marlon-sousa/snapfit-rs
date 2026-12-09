#![deny(warnings)]
//! Chapter 18: singletons whose constructor, factory or builder is awaited, and a container built by `new().await`.

use snapfit::container;
use std::sync::Arc;
use std::time::Duration;

// ANCHOR: network
/// Stands in for a trip over the network: it waits without holding the thread.
async fn over_the_network() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}
// ANCHOR_END: network

pub struct ShopConfig {
    pub database_address: String,
    pub payment_account: String,
    pub mail_server: String,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self {
            database_address: "orders.db.internal:5432".to_string(),
            payment_account: "acct_shop".to_string(),
            mail_server: "mail.internal:25".to_string(),
        }
    }
}

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: database
pub struct Database {
    address: String,
}

impl Database {
    pub async fn connect(config: Arc<ShopConfig>) -> Self {
        println!(
            "The database is connecting to {}...",
            config.database_address
        );
        over_the_network().await;
        println!("The database is connected.");
        Self {
            address: config.database_address.clone(),
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}
// ANCHOR_END: database

// ANCHOR: payments
pub trait PaymentGateway: Send + Sync {
    fn name(&self) -> String;
}

pub struct StripeGateway {
    account: String,
}

impl StripeGateway {
    pub async fn sign_in(account: &str) -> Self {
        println!("Stripe is signing in as {account}...");
        over_the_network().await;
        println!("Stripe is signed in.");
        Self {
            account: account.to_string(),
        }
    }
}

impl PaymentGateway for StripeGateway {
    fn name(&self) -> String {
        format!("Stripe, as {}", self.account)
    }
}
// ANCHOR_END: payments

// ANCHOR: mailer
pub struct Mailer {
    server: String,
}

#[bon::bon]
impl Mailer {
    #[builder(start_fn = builder)]
    pub async fn new(config: Arc<ShopConfig>) -> Self {
        println!("The mailer is greeting {}...", config.mail_server);
        over_the_network().await;
        println!("The mailer is ready.");
        Self {
            server: config.mail_server.clone(),
        }
    }

    pub fn server(&self) -> &str {
        &self.server
    }
}
// ANCHOR_END: mailer

pub struct OrderService {
    db: Arc<Database>,
    payments: Arc<dyn PaymentGateway>,
    mailer: Arc<Mailer>,
}

impl OrderService {
    pub fn new(db: Arc<Database>, payments: Arc<dyn PaymentGateway>, mailer: Arc<Mailer>) -> Self {
        Self {
            db,
            payments,
            mailer,
        }
    }

    pub fn describe(&self) -> String {
        format!(
            "orders are stored at {}, paid through {} and confirmed by mail from {}",
            self.db.address(),
            self.payments.name(),
            self.mailer.server()
        )
    }
}

// ANCHOR: container
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = factory)]
    payments: Arc<dyn PaymentGateway>,

    #[singleton(deps = [config], async = true, build = builder)]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
// ANCHOR_END: container

// ANCHOR: factory
impl ShopContainerFactories for ShopContainer {
    async fn build_payments(inputs: ShopContainerPaymentsInputs) -> Arc<dyn PaymentGateway> {
        let ShopContainerPaymentsInputs { config } = inputs;
        Arc::new(StripeGateway::sign_in(&config.payment_account).await)
    }
}
// ANCHOR_END: factory

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let shop = ShopContainer::new().await;
    println!("The shop is open.");

    let orders = shop.get_orders();
    println!("{}.", orders.describe());
    println!(
        "Asking again waits for nothing, and gives the same service: {}.",
        Arc::ptr_eq(&orders, &shop.get_orders())
    );
}
// ANCHOR_END: run
