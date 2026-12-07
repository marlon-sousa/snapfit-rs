//! A shop whose cart is built by `new` and one whose session is built by a
//! factory, each afresh on every get, from the shop's own config.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

pub struct ShopConfig {
    pub store_name: &'static str,
}

impl ShopConfig {
    pub fn new() -> Self {
        Self {
            store_name: "Northwind",
        }
    }
}

static NEXT_CART_ID: AtomicU32 = AtomicU32::new(1);

pub struct Cart {
    pub id: u32,
    pub config: Arc<ShopConfig>,
}

impl Cart {
    pub fn new(config: Arc<ShopConfig>) -> Self {
        Self {
            id: NEXT_CART_ID.fetch_add(1, Ordering::Relaxed),
            config,
        }
    }
}

#[container]
pub struct CartShop {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config])]
    cart: Cart,
}

static NEXT_SESSION_ID: AtomicU32 = AtomicU32::new(1);

pub struct AuthSession {
    pub id: u32,
    pub realm: String,
    pub config: Arc<ShopConfig>,
}

#[container]
pub struct SessionShop {
    #[singleton]
    config: Arc<ShopConfig>,

    #[transient(deps = [config], build = factory)]
    session: AuthSession,
}

impl SessionShopFactories for SessionShop {
    fn build_session(inputs: SessionShopSessionInputs) -> AuthSession {
        let SessionShopSessionInputs { config } = inputs;
        AuthSession {
            id: NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed),
            realm: format!("{}-auth", config.store_name),
            config,
        }
    }
}
