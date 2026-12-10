#![deny(warnings)]
//! Chapter 18: fields that are awaited and can fail, said once in `field_defaults`, and a container built by `try_new().await`.

use snapfit::container;
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Stands in for the network: whether the database answers when the shop starts.
static DATABASE_ANSWERS: AtomicBool = AtomicBool::new(true);

/// Stands in for a trip over the network: it waits without holding the thread.
async fn over_the_network() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

pub struct ShopConfig {
    pub database_address: String,
    pub payment_provider: String,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self {
            database_address: "orders.db.internal:5432".to_string(),
            payment_provider: "stripe".to_string(),
        }
    }
}

impl Default for ShopConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ANCHOR: database
#[derive(Debug)]
pub struct ConnectError {
    pub address: String,
}

impl fmt::Display for ConnectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "nothing answered at {}", self.address)
    }
}

impl Error for ConnectError {}

pub struct Database {
    address: String,
}

impl Database {
    pub async fn connect(config: Arc<ShopConfig>) -> Result<Self, ConnectError> {
        let address = config.database_address.clone();
        over_the_network().await;
        if DATABASE_ANSWERS.load(Ordering::SeqCst) {
            Ok(Self { address })
        } else {
            Err(ConnectError { address })
        }
    }

    pub fn address(&self) -> &str {
        &self.address
    }
}
// ANCHOR_END: database

pub trait PaymentGateway: Send + Sync {
    fn name(&self) -> &'static str;
}

pub struct StripeGateway;

impl StripeGateway {
    pub async fn sign_in() -> Self {
        over_the_network().await;
        Self
    }
}

impl PaymentGateway for StripeGateway {
    fn name(&self) -> &'static str {
        "Stripe"
    }
}

pub struct OrderService {
    db: Arc<Database>,
    payments: Arc<dyn PaymentGateway>,
}

impl OrderService {
    pub fn new(db: Arc<Database>, payments: Arc<dyn PaymentGateway>) -> Self {
        Self { db, payments }
    }

    pub fn describe(&self) -> String {
        format!(
            "orders are stored at {} and paid through {}",
            self.db.address(),
            self.payments.name()
        )
    }
}

// ANCHOR: container
#[container(field_defaults(async = true, fallible = true))]
pub struct ShopContainer {
    #[singleton(async = false, fallible = false)]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], build = factory)]
    payments: Arc<dyn PaymentGateway>,

    #[singleton(deps = [db, payments], async = false, fallible = false)]
    orders: Arc<OrderService>,
}
// ANCHOR_END: container

// ANCHOR: factory
impl ShopContainerFactories for ShopContainer {
    async fn build_payments(
        inputs: ShopContainerPaymentsInputs,
    ) -> Result<Arc<dyn PaymentGateway>, Box<dyn Error + Send + Sync>> {
        let ShopContainerPaymentsInputs { config } = inputs;
        match config.payment_provider.as_str() {
            "stripe" => Ok(Arc::new(StripeGateway::sign_in().await)),
            other => Err(format!("no payment provider is called {other}").into()),
        }
    }
}
// ANCHOR_END: factory

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    open_the_shop().await;
    DATABASE_ANSWERS.store(false, Ordering::SeqCst);
    open_the_shop().await;
}

async fn open_the_shop() {
    match ShopContainer::try_new().await {
        Ok(shop) => println!("The shop is open: {}.", shop.get_orders().describe()),
        Err(error) => {
            println!("The shop could not open: {error}.");
            if let Some(cause) = error.source() {
                println!("Its own error: {cause}.");
            }
        }
    }
}
// ANCHOR_END: run
