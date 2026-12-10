//! A transient built afresh by an async builder that can fail, in a
//! container that stays sync: the builder's awaited finish refuses a parcel
//! the scale finds too heavy.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use snapfit::container;

#[derive(Default)]
pub struct Scale {
    weighed: AtomicUsize,
}

impl Scale {
    async fn weigh(&self) -> u32 {
        match self.weighed.fetch_add(1, Ordering::SeqCst) {
            0 => 5,
            _ => 50,
        }
    }
}

pub struct Parcel {
    pub kilograms: u32,
}

pub struct ParcelLabel {
    scale: Option<Arc<Scale>>,
}

impl Parcel {
    pub fn label() -> ParcelLabel {
        ParcelLabel { scale: None }
    }
}

impl ParcelLabel {
    pub fn scale(self, scale: Arc<Scale>) -> Self {
        Self { scale: Some(scale) }
    }

    pub async fn ship(self) -> Result<Parcel, &'static str> {
        let kilograms = match self.scale {
            Some(scale) => scale.weigh().await,
            None => 0,
        };
        if kilograms > 20 {
            return Err("the parcel is too heavy to ship");
        }
        Ok(Parcel { kilograms })
    }
}

#[container]
pub struct Depot {
    #[singleton(build = default)]
    scale: Arc<Scale>,

    #[transient(
        deps = [scale],
        async = true,
        fallible = true,
        build = builder(start = label, finish = ship)
    )]
    parcel: Parcel,
}
