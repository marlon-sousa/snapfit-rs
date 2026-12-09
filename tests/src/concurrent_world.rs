//! What the scenarios about concurrent builds recorded, kept apart from the rest of the world.

use std::thread;

use futures::executor::block_on;
use snapfit::BuildError;

use crate::concurrent_containers::beside_singletons::{Counter, Kiosk};
use crate::concurrent_containers::defaulted::DefaultedShop;
use crate::concurrent_containers::{ConcurrentShop, Desk, Office, SequentialShop, take_events};

#[derive(Default)]
pub struct ConcurrentRuns {
    events: Vec<&'static str>,
    failure: Option<BuildError>,
    counter: Option<Counter>,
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

    /// Builds the kiosk by its synchronous `new()`, then awaits its database's getter.
    pub fn build_kiosk_and_get_its_database(&mut self) {
        let ((), events) = build_on_a_thread(async {
            let kiosk = Kiosk::new();
            let _database = kiosk.get_database().await;
        });
        self.events = events;
    }

    pub fn counter(&self) -> &Counter {
        self.counter
            .as_ref()
            .expect("the counter must be built before Then assertions")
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
            .expect("the office must have failed to build before Then assertions")
    }
}
