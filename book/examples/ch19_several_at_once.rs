#![deny(warnings)]
//! Chapter 19: the same shop started one field after another, and with `concurrent_build = true`.

use snapfit::container;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

// ANCHOR: network
/// How many trips have started since the shop began to open.
static TRIPS_STARTED: AtomicUsize = AtomicUsize::new(0);
/// Whether, when the first trip ended, all three had already started.
static ALL_UNDER_WAY: AtomicBool = AtomicBool::new(false);
/// Whether a trip has ended since the shop began to open.
static ONE_ENDED: AtomicBool = AtomicBool::new(false);

/// Stands in for a trip over the network that takes this long: it waits without holding the thread,
/// and notes whether every trip was under way when the first one ended.
async fn over_the_network(milliseconds: u64) {
    TRIPS_STARTED.fetch_add(1, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    if !ONE_ENDED.swap(true, Ordering::SeqCst) {
        ALL_UNDER_WAY.store(TRIPS_STARTED.load(Ordering::SeqCst) == 3, Ordering::SeqCst);
    }
}

/// Forgets the trips of the last opening.
fn start_counting() {
    TRIPS_STARTED.store(0, Ordering::SeqCst);
    ONE_ENDED.store(false, Ordering::SeqCst);
}
// ANCHOR_END: network

#[derive(Default)]
pub struct ShopConfig;

impl ShopConfig {
    pub fn new() -> Self {
        Self
    }
}

// ANCHOR: services
pub struct Database;

impl Database {
    pub async fn connect(_config: Arc<ShopConfig>) -> Self {
        over_the_network(300).await;
        Self
    }
}

pub struct StripeGateway;

impl StripeGateway {
    pub async fn sign_in(_config: Arc<ShopConfig>) -> Self {
        over_the_network(100).await;
        Self
    }
}

pub struct Mailer;

impl Mailer {
    pub async fn greet(_config: Arc<ShopConfig>) -> Self {
        over_the_network(200).await;
        Self
    }
}
// ANCHOR_END: services

pub struct OrderService;

impl OrderService {
    pub fn new(_db: Arc<Database>, _payments: Arc<StripeGateway>, _mailer: Arc<Mailer>) -> Self {
        Self
    }
}

// ANCHOR: in_turn
#[container]
pub struct ShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [config], async = true, build = constructor(greet))]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
// ANCHOR_END: in_turn

// ANCHOR: at_once
#[container(concurrent_build = true)]
pub struct QuickShopContainer {
    #[singleton]
    config: Arc<ShopConfig>,

    #[singleton(deps = [config], async = true, build = constructor(connect))]
    db: Arc<Database>,

    #[singleton(deps = [config], async = true, build = constructor(sign_in))]
    payments: Arc<StripeGateway>,

    #[singleton(deps = [config], async = true, build = constructor(greet))]
    mailer: Arc<Mailer>,

    #[singleton(deps = [db, payments, mailer])]
    orders: Arc<OrderService>,
}
// ANCHOR_END: at_once

// ANCHOR: run
#[tokio::main(flavor = "current_thread")]
async fn main() {
    start_counting();
    let started = Instant::now();
    let _shop = ShopContainer::new().await;
    let in_turn = started.elapsed();
    println!(
        "One after another, all three trips were under way before the first one ended: {}.",
        ALL_UNDER_WAY.load(Ordering::SeqCst)
    );

    start_counting();
    let started = Instant::now();
    let _quick_shop = QuickShopContainer::new().await;
    let at_once = started.elapsed();
    println!(
        "Several at once, all three trips were under way before the first one ended: {}.",
        ALL_UNDER_WAY.load(Ordering::SeqCst)
    );

    println!(
        "Starting several at once was quicker: {}.",
        at_once < in_turn
    );
}
// ANCHOR_END: run
