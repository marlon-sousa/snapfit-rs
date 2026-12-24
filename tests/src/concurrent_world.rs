//! What the scenarios about concurrent builds recorded, kept apart from the rest of the world.

use std::panic::AssertUnwindSafe;
use std::thread;

use futures::FutureExt;
use futures::executor::block_on;
use snapfit::BuildError;

use crate::concurrent_containers::by_value::{Kiosks, Library};
use crate::concurrent_containers::chained::Warehouse;
use crate::concurrent_containers::defaulted::DefaultedShop;
use crate::concurrent_containers::fresh_values::{Agency, ConcurrentMarket, SequentialMarket};
use crate::concurrent_containers::interrupted::{BrokenCafe, Cafe};
use crate::concurrent_containers::no_async_singleton::{Counter, Kiosk};
use crate::concurrent_containers::{ConcurrentShop, Desk, Office, SequentialShop, take_events};

#[derive(Default)]
pub struct ConcurrentRuns {
    events: Vec<&'static str>,
    failure: Option<BuildError>,
    counter: Option<Counter>,
    top_height: Option<usize>,
    price_clones: Option<usize>,
    panic: Option<&'static str>,
    future_size: Option<usize>,
}

/// Awaits `building` on a thread of its own, which it is moved to, so that
/// what it records is its own, and gives back what it recorded and returned.
fn build_on_a_thread<F>(building: F) -> (F::Output, Vec<&'static str>)
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    thread::spawn(move || (block_on(building), take_events()))
        .join()
        .expect("the build does not panic")
}

impl ConcurrentRuns {
    pub fn build_concurrent_shop(&mut self) {
        let (_shop, events) = build_on_a_thread(ConcurrentShop::new());
        self.events = events;
    }

    pub fn build_defaulted_shop(&mut self) {
        let (_shop, events) = build_on_a_thread(DefaultedShop::new());
        self.events = events;
    }

    pub fn build_sequential_shop(&mut self) {
        let (_shop, events) = build_on_a_thread(SequentialShop::new());
        self.events = events;
    }

    pub fn build_desk(&mut self) {
        let (_desk, events) = build_on_a_thread(Desk::new());
        self.events = events;
    }

    /// Built by the synchronous `new()` a container with nothing async has.
    pub fn build_counter(&mut self) {
        self.counter = Some(Counter::new());
    }

    /// By its synchronous `new()`, then its database's getter is awaited.
    pub fn build_kiosk_and_get_its_database(&mut self) {
        let kiosk: Kiosk = Kiosk::new();
        let ((), events) = build_on_a_thread(async move {
            let _database = kiosk.get_database().await;
        });
        self.events = events;
    }

    pub fn counter(&self) -> &Counter {
        self.counter
            .as_ref()
            .expect("the counter must be built before Then assertions")
    }

    pub fn get_concurrent_offer(&mut self) {
        let ((), events) = build_on_a_thread(async {
            let _offer = ConcurrentMarket::new().get_offer().await;
        });
        self.events = events;
    }

    pub fn get_concurrent_offer_through_its_provider(&mut self) {
        let ((), events) = build_on_a_thread(async {
            let provider = ConcurrentMarket::new().get_offer_provider();
            let _offer = provider.get().await;
        });
        self.events = events;
    }

    pub fn get_sequential_offer(&mut self) {
        let ((), events) = build_on_a_thread(async {
            let _offer = SequentialMarket::new().get_offer().await;
        });
        self.events = events;
    }

    pub fn try_get_booking(&mut self) {
        let (booking, events) = build_on_a_thread(async { Agency::new().try_get_booking().await });
        self.failure = booking.err();
        self.events = events;
    }

    /// Spawned from another async body, as a server's `main` would, where
    /// rustc must prove the build `Send`.
    pub fn build_warehouse(&mut self) {
        let (warehouse, _events) =
            build_on_a_thread(async { build_on_a_thread(Warehouse::new()).0 });
        self.top_height = Some(warehouse.get_p30().height);
    }

    pub fn build_kiosks(&mut self) {
        let (kiosks, _events) = build_on_a_thread(Kiosks::new());
        self.price_clones = Some(kiosks.prices.clones());
    }

    pub fn build_cafe(&mut self) {
        let (cafe, events) = build_on_a_thread(Cafe::try_new());
        self.failure = cafe.err();
        self.events = events;
    }

    pub fn build_broken_cafe(&mut self) {
        let (built, events) = build_on_a_thread(AssertUnwindSafe(BrokenCafe::new()).catch_unwind());
        self.panic = built
            .err()
            .and_then(|payload| payload.downcast_ref::<&'static str>().copied());
        self.events = events;
    }

    /// Polls the build once, which starts it, then drops it, as a timeout would.
    pub fn start_and_drop_broken_cafe(&mut self) {
        let ((), events) = build_on_a_thread(async {
            let started = BrokenCafe::new().now_or_never();
            assert!(started.is_none(), "the build waits for the boiler");
        });
        self.events = events;
    }

    pub fn measure_library(&mut self) {
        self.future_size = Some(size_of_val(&Library::new()));
    }

    pub fn future_size(&self) -> Option<usize> {
        self.future_size
    }

    pub fn panic(&self) -> Option<&'static str> {
        self.panic
    }

    pub fn top_height(&self) -> Option<usize> {
        self.top_height
    }

    pub fn price_clones(&self) -> Option<usize> {
        self.price_clones
    }

    pub fn build_office(&mut self) {
        let (office, events) = build_on_a_thread(Office::try_new());
        self.failure = office.err();
        self.events = events;
    }

    pub fn events(&self) -> &[&'static str] {
        &self.events
    }

    pub fn failure(&self) -> &BuildError {
        self.failure
            .as_ref()
            .expect("a build must have failed before Then assertions")
    }
}
