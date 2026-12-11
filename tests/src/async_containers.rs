//! Async containers: a shop whose gateway connects by an awaited
//! constructor, and, in submodules, an office whose singletons are built by
//! an awaited `new`, `implementation` and static dispatch, a bank whose
//! async implementations take every other form, and two kiosks whose async
//! field can fail.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

use crate::services::ShopConfig;

pub mod bank;
pub mod kiosk;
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

    #[singleton(deps = [gateway], async = false)]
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
