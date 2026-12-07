use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

use crate::services::ShopConfig;

pub struct PaymentGateway {
    pub connected_to: &'static str,
}

impl PaymentGateway {
    pub async fn connect(config: Arc<ShopConfig>) -> Result<Self, Box<dyn Error + Send + Sync>> {
        Ok(Self {
            connected_to: config.store_name,
        })
    }
}

pub struct OrderService {
    gateway: Arc<PaymentGateway>,
}

impl OrderService {
    pub fn new(gateway: Arc<PaymentGateway>) -> Self {
        Self { gateway }
    }

    pub fn gateway_ref(&self) -> Arc<PaymentGateway> {
        Arc::clone(&self.gateway)
    }
}

#[container(mode = "async")]
pub struct AsyncShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async, build = constructor(connect))]
    gateway: Arc<PaymentGateway>,

    #[singleton(deps = [gateway])]
    orders: Arc<OrderService>,

    #[transient(deps = [gateway])]
    payment: Payment,
}

static NEXT_PAYMENT_ID: AtomicU32 = AtomicU32::new(1);

/// A payment made afresh on every get, through the gateway the async
/// container connected at startup.
pub struct Payment {
    pub id: u32,
    pub gateway: Arc<PaymentGateway>,
}

impl Payment {
    pub fn new(gateway: Arc<PaymentGateway>) -> Self {
        Self {
            id: NEXT_PAYMENT_ID.fetch_add(1, Ordering::Relaxed),
            gateway,
        }
    }
}

static NEXT_PRICE_LIST_ID: AtomicU32 = AtomicU32::new(1);

pub struct PriceList {
    pub id: u32,
}

impl PriceList {
    pub fn new() -> Self {
        Self {
            id: NEXT_PRICE_LIST_ID.fetch_add(1, Ordering::Relaxed),
        }
    }
}

pub struct Quote {
    pub prices: PriceList,
}

impl Quote {
    pub fn new(prices: PriceList) -> Self {
        Self { prices }
    }
}

/// Built once, it makes a fresh price list through its provider whenever it is asked.
pub struct Catalog {
    prices: LayeredShopContainerPricesProvider,
}

impl Catalog {
    pub fn new(prices: LayeredShopContainerPricesProvider) -> Self {
        Self { prices }
    }

    pub fn price_list(&self) -> PriceList {
        self.prices.get()
    }
}

pub trait Notifier: Send + Sync {
    fn channel(&self) -> String;
}

struct EmailNotifier {
    sender: String,
}

impl Notifier for EmailNotifier {
    fn channel(&self) -> String {
        format!("email:{}", self.sender)
    }
}

/// A transient that feeds another transient a value and a singleton its
/// provider, plus a trait-object singleton that only a factory can make.
#[container]
pub struct LayeredShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient]
    prices: PriceList,

    #[transient(deps = [prices])]
    quote: Quote,

    #[singleton(deps = [prices])]
    catalog: Arc<Catalog>,

    #[singleton(deps = [config], build = factory)]
    notifier: Arc<dyn Notifier>,
}

impl LayeredShopContainerFactories for LayeredShopContainer {
    fn build_notifier(inputs: LayeredShopContainerNotifierInputs) -> Arc<dyn Notifier> {
        Arc::new(EmailNotifier {
            sender: inputs.config.store_name.to_lowercase(),
        })
    }
}
