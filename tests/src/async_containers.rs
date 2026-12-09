//! Async containers: a shop whose gateway connects by an awaited
//! constructor, an office whose singletons are built by an awaited `new`,
//! `implementation` and static dispatch, and two kiosks whose async field
//! can fail.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

use crate::services::ShopConfig;

pub mod office;

pub struct PaymentGateway {
    pub connected_to: &'static str,
}

impl PaymentGateway {
    pub async fn connect(config: Arc<ShopConfig>) -> Self {
        Self {
            connected_to: config.store_name,
        }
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

#[container]
pub struct AsyncShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    gateway: Arc<PaymentGateway>,

    #[singleton(deps = [gateway])]
    orders: Arc<OrderService>,

    #[transient(deps = [gateway])]
    payment: Payment,
}

static NEXT_PAYMENT_ID: AtomicU32 = AtomicU32::new(1);

/// A payment made afresh on every get, through the gateway the async
/// container connected when it was built.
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

#[derive(Default)]
pub struct Region;

/// A terminal that connects asynchronously, or fails to.
pub struct Terminal {
    pub till: &'static str,
}

impl Terminal {
    pub async fn connect(_region: Arc<Region>) -> Result<Self, String> {
        Ok(Self { till: "till 1" })
    }

    pub async fn connect_offline(_region: Arc<Region>) -> Result<Self, String> {
        Err("the terminal is offline".to_string())
    }
}

#[container]
pub struct KioskContainer {
    #[singleton(build = default)]
    region: Arc<Region>,

    #[singleton(deps = [region], async = true, fallible = true, build = constructor(connect))]
    terminal: Arc<Terminal>,
}

#[container]
pub struct OfflineKioskContainer {
    #[singleton(build = default)]
    region: Arc<Region>,

    #[singleton(
        deps = [region],
        async = true,
        fallible = true,
        build = constructor(connect_offline)
    )]
    terminal: Arc<Terminal>,
}
