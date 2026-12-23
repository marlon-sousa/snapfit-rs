//! Containers built concurrently that show what sharing a singleton costs:
//! one whose shared singleton counts its clones, one whose builds are large.

use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use snapfit::container;

use super::wait;

/// Prices kept by value, which count how often they are cloned.
pub struct PriceList {
    clones: Arc<AtomicUsize>,
}

impl PriceList {
    pub async fn new() -> Self {
        Self {
            clones: Arc::default(),
        }
    }

    pub fn clones(&self) -> usize {
        self.clones.load(Ordering::Relaxed)
    }
}

impl Clone for PriceList {
    fn clone(&self) -> Self {
        self.clones.fetch_add(1, Ordering::Relaxed);
        Self {
            clones: Arc::clone(&self.clones),
        }
    }
}

pub struct Till;

impl Till {
    pub fn new(_prices: PriceList) -> Self {
        Self
    }
}

/// Prices two tills need, each of which receives a clone.
#[container(concurrent_build = true)]
pub struct Kiosks {
    #[singleton(async = true)]
    pub prices: PriceList,
    #[singleton(deps = [prices])]
    north: Arc<Till>,
    #[singleton(deps = [prices])]
    south: Arc<Till>,
}

/// How much each catalogue holds while it waits.
pub const PAGE: usize = 16 * 1024;

pub struct Catalogue;

impl Catalogue {
    pub async fn load() -> Self {
        let page = [1_u8; PAGE];
        wait(1).await;
        black_box(&page);
        Self
    }
}

pub struct Index;

impl Index {
    pub fn new(_books: Arc<Catalogue>, _films: Arc<Catalogue>) -> Self {
        Self
    }
}

/// Two catalogues, each building with a large buffer, and an index of both.
#[container(concurrent_build = true)]
pub struct Library {
    #[singleton(async = true, build = constructor(load))]
    books: Arc<Catalogue>,
    #[singleton(async = true, build = constructor(load))]
    films: Arc<Catalogue>,
    #[singleton(deps = [books, films])]
    index: Arc<Index>,
}
