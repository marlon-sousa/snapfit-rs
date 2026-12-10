//! Steps of the scenarios about async fields built by a factory or a builder.

use std::error::Error;
use std::sync::Arc;

use cucumber::{then, when};

use crate::world::ContainerWorld;

#[when(
    "the kitchen whose pantry is built by an async factory and its menu by a sync one is opened"
)]
async fn when_kitchen_opened(world: &mut ContainerWorld) {
    world.built.async_builds.open_kitchen().await;
}

#[when("the kitchen is built on another thread")]
fn when_kitchen_built_on_another_thread(world: &mut ContainerWorld) {
    world.built.async_builds.open_kitchen_on_another_thread();
}

#[then(
    "the chef should cook from the pantry the async factory stocked and the menu the sync factory wrote"
)]
fn then_chef_uses_both_factories(world: &mut ContainerWorld) {
    let kitchen = world.built.async_builds.kitchen();
    let chef = kitchen.get_chef();

    assert_eq!(chef.pantry.shelves, 12);
    assert!(Arc::ptr_eq(&chef.pantry, &kitchen.get_pantry()));
    assert!(Arc::ptr_eq(&chef.pantry.config, &kitchen.get_config()));
    assert_eq!(chef.menu.dishes, ["soup", "bread"]);
    assert!(Arc::ptr_eq(&chef.menu, &kitchen.get_menu()));
}

#[when("the canteen whose stove's async factory fails is opened")]
async fn when_canteen_opened(world: &mut ContainerWorld) {
    world.built.async_builds.open_canteen().await;
}

#[then(
    "try_new should return a BuildError naming the stove of Canteen, whose source says the stove did not light"
)]
fn then_canteen_failure_names_the_stove(world: &mut ContainerWorld) {
    let failure = world.built.async_builds.failure();

    assert_eq!(failure.container(), "Canteen");
    assert_eq!(failure.field(), "stove");
    assert_eq!(
        failure.source().map(ToString::to_string).as_deref(),
        Some("the stove did not light")
    );
}

#[when(
    "the bakery whose oven bon builds and whose delivery a hand-written builder dispatches is opened"
)]
async fn when_bakery_opened(world: &mut ContainerWorld) {
    world.built.async_builds.open_bakery().await;
}

#[then("the oven should be heated by its awaited bon builder with the container's config")]
fn then_oven_heated(world: &mut ContainerWorld) {
    let bakery = world.built.async_builds.bakery();
    let oven = bakery.get_oven();

    assert_eq!(oven.degrees, 220);
    assert!(Arc::ptr_eq(&oven.config, &bakery.get_config()));
}

#[then("the delivery should be dispatched by its awaited finish, from the container's config")]
fn then_delivery_dispatched(world: &mut ContainerWorld) {
    let bakery = world.built.async_builds.bakery();
    let delivery = bakery.get_delivery();

    assert_eq!(delivery.status, "dispatched");
    assert!(Arc::ptr_eq(&delivery.origin, &bakery.get_config()));
}

#[when("the counter whose ticket is built by an async factory issues two tickets")]
async fn when_counter_issues_two_tickets(world: &mut ContainerWorld) {
    world.built.async_builds.issue_two_tickets().await;
}

#[then("each ticket should be built afresh by the awaited factory, numbered 1 and 2")]
fn then_each_ticket_is_fresh(world: &mut ContainerWorld) {
    assert_eq!(world.built.async_builds.tickets(), [1, 2]);
}

#[when(
    "the switchboard places a call to the north server, whose async factory awaits a line from its provider"
)]
async fn when_call_placed(world: &mut ContainerWorld) {
    world.built.async_builds.place_call().await;
}

#[then(
    "the call should reach the north server, read from the borrowed context, on the line's port 443"
)]
fn then_call_reaches_north(world: &mut ContainerWorld) {
    let call = world.built.async_builds.call();

    assert_eq!(call.server, "north");
    assert_eq!(call.port, 443);
}

#[when(
    "the depot whose parcel an async builder ships, unless the scale finds it too heavy, ships two parcels"
)]
async fn when_depot_ships_two_parcels(world: &mut ContainerWorld) {
    world.built.async_builds.ship_two_parcels().await;
}

#[then("the first try_get should return the parcel the awaited finish shipped, weighing 5 kg")]
fn then_first_parcel_shipped(world: &mut ContainerWorld) {
    assert_eq!(world.built.async_builds.shipped().kilograms, 5);
}

#[then(
    "the second try_get should return a BuildError naming the parcel of Depot, whose source says it is too heavy to ship"
)]
fn then_second_parcel_refused(world: &mut ContainerWorld) {
    let refusal = world.built.async_builds.refused();

    assert_eq!(refusal.container(), "Depot");
    assert_eq!(refusal.field(), "parcel");
    assert_eq!(
        refusal.source().map(ToString::to_string).as_deref(),
        Some("the parcel is too heavy to ship")
    );
}
