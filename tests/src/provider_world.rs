//! What the scenarios about providers built, kept apart from the rest of the world.

use std::thread;

use crate::provider_containers::counters::Counters;
use crate::provider_containers::{Cart, Shop};

/// What one cart read: its id, and whether it holds the container's config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CartRead {
    pub id: usize,
    pub shares_config: bool,
}

#[derive(Default)]
pub struct ProviderRuns {
    shop: Option<Shop>,
    counters: Option<Counters>,
}

impl ProviderRuns {
    pub fn open_shop(&mut self) {
        self.shop = Some(Shop::new());
    }

    pub fn shop(&self) -> &Shop {
        self.shop
            .as_ref()
            .expect("the shop must be opened before Then assertions")
    }

    pub fn open_counters(&mut self) {
        self.counters = Some(Counters::new());
    }

    pub fn counters(&self) -> &Counters {
        self.counters
            .as_ref()
            .expect("the counters must be opened before Then assertions")
    }

    /// Two carts the checkout starts.
    pub fn checkout_carts(&self) -> [CartRead; 2] {
        let shop = self.shop();
        let checkout = shop.get_checkout();
        [checkout.start(), checkout.start()].map(|cart| read(shop, &cart))
    }

    /// Two carts of the provider the container hands out.
    pub fn provided_carts(&self) -> [CartRead; 2] {
        let shop = self.shop();
        let provider = shop.get_cart_provider();
        [provider.get(), provider.get()].map(|cart| read(shop, &cart))
    }

    /// A cart made on another thread by a clone of the container's
    /// provider, and one the provider kept here made after it.
    pub fn carts_from_two_threads(&self) -> [CartRead; 2] {
        let shop = self.shop();
        let provider = shop.get_cart_provider();
        let moved = provider.clone();
        let there = thread::spawn(move || moved.get())
            .join()
            .expect("the thread making a cart must not panic");
        [there, provider.get()].map(|cart| read(shop, &cart))
    }
}

fn read(shop: &Shop, cart: &Cart) -> CartRead {
    CartRead {
        id: cart.id,
        shares_config: std::sync::Arc::ptr_eq(&cart.config, &shop.get_config()),
    }
}
