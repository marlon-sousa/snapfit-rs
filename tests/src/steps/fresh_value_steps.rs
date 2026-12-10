//! Steps of the scenarios whose transient's getter, or its provider's
//! `get`, builds its async fresh values concurrently.

use std::error::Error;

use cucumber::{then, when};

use crate::world::ContainerWorld;

#[when("an offer is asked of the market, which builds fresh values concurrently")]
fn when_concurrent_offer(world: &mut ContainerWorld) {
    world.built.concurrent.get_concurrent_offer();
}

#[when("an offer is asked of the market's offer provider, under concurrent_build = true")]
fn when_concurrent_offer_through_provider(world: &mut ContainerWorld) {
    world
        .built
        .concurrent
        .get_concurrent_offer_through_its_provider();
}

#[when("an offer is asked of the market, which builds fresh values one after another")]
fn when_sequential_offer(world: &mut ContainerWorld) {
    world.built.concurrent.get_sequential_offer();
}

#[then("the stock should start before the quote finishes, and the offer only once both finish")]
fn then_fresh_values_overlap(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "quote started",
            "stock started",
            "quote finished",
            "stock finished",
            "offer started",
        ]
    );
}

#[then("the quote should finish before the stock starts, and the offer come last")]
fn then_fresh_values_follow_each_other(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "quote started",
            "quote finished",
            "stock started",
            "stock finished",
            "offer started",
        ]
    );
}

#[when("a booking is asked of the agency, whose rate fails while its ledger is still opening")]
fn when_booking_asked(world: &mut ContainerWorld) {
    world.built.concurrent.try_get_booking();
}

#[then("try_get_booking should return the rate's failure, naming the field rate of Agency")]
fn then_booking_returns_rate_failure(world: &mut ContainerWorld) {
    let failure = world.built.concurrent.failure();

    assert_eq!(failure.container(), "Agency");
    assert_eq!(failure.field(), "rate");
    assert_eq!(
        failure.source().map(ToString::to_string).as_deref(),
        Some("the rate service is offline")
    );
}

#[then(
    "the ledger should finish opening, and neither the summary, which needs it, nor the booking should start"
)]
fn then_ledger_finishes_and_nothing_else_starts(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "ledger started",
            "rate started",
            "rate failed",
            "ledger finished",
        ]
    );
}
