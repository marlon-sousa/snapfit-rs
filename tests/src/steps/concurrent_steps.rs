use std::error::Error;
use std::sync::Arc;

use cucumber::{then, when};

use crate::world::ContainerWorld;

#[when("the shop whose database and payments each wait on the network is built concurrently")]
fn when_concurrent_shop_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_concurrent_shop();
}

#[when(
    "the shop whose database and payments are async only through its field_defaults is built concurrently"
)]
fn when_defaulted_shop_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_defaulted_shop();
}

#[when("the shop whose database and payments each wait on the network is built one after another")]
fn when_sequential_shop_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_sequential_shop();
}

#[then(
    "the payments should start before the database finishes, and the checkout only once both finish"
)]
fn then_builds_overlap(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "database started",
            "payments started",
            "database finished",
            "payments finished",
            "checkout started",
        ]
    );
}

#[then("the database should finish before the payments start, and the checkout come last")]
fn then_builds_follow_each_other(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "database started",
            "database finished",
            "payments started",
            "payments finished",
            "checkout started",
        ]
    );
}

#[when("the office whose cache fails while its ledger is still opening is built")]
fn when_office_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_office();
}

#[then("try_new should return the cache's failure, naming the field cache of Office")]
fn then_office_returns_cache_failure(world: &mut ContainerWorld) {
    let failure = world.built.concurrent.failure();

    assert_eq!(failure.container(), "Office");
    assert_eq!(failure.field(), "cache");
    assert_eq!(
        failure.source().map(ToString::to_string).as_deref(),
        Some("the cache is offline")
    );
}

#[then("the ledger should finish opening, and the report, which needs it, should never start")]
fn then_ledger_drains_and_report_never_starts(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "ledger started",
            "cache started",
            "cache failed",
            "ledger finished",
        ]
    );
}

#[when("the desk whose notifier needs only its quick inbox, beside a slow archive, is built")]
fn when_desk_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_desk();
}

#[then(
    "the notifier should start as soon as the inbox finishes, while the archive is still opening"
)]
fn then_notifier_starts_before_archive_finishes(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        [
            "archive started",
            "inbox started",
            "inbox finished",
            "notifier started",
            "archive finished",
        ]
    );
}

#[when("the counter, which has nothing async and says concurrent_build = false, is built")]
fn when_counter_built(world: &mut ContainerWorld) {
    world.built.concurrent.build_counter();
}

#[then("it should be built by its synchronous new, holding its settings")]
fn then_counter_built_by_new(world: &mut ContainerWorld) {
    let counter = world.built.concurrent.counter();

    assert!(Arc::ptr_eq(
        &counter.get_settings(),
        &counter.get_settings()
    ));
}

#[when(
    "the kiosk, whose only async field is a transient and which says concurrent_build = true, is built by its synchronous new and asked for its database"
)]
fn when_kiosk_asked_for_database(world: &mut ContainerWorld) {
    world.built.concurrent.build_kiosk_and_get_its_database();
}

#[then("the database should be connected when its getter is awaited")]
fn then_kiosk_database_connected(world: &mut ContainerWorld) {
    assert_eq!(
        world.built.concurrent.events(),
        ["database started", "database finished"]
    );
}
