//! Steps that open the containers whose fields follow the container's
//! field_defaults, and check how each field was built.

use std::error::Error;
use std::sync::Arc;

use cucumber::{then, when};

use crate::defaults_containers::console::{ConsoleSessionError, Locked};
use crate::world::ContainerWorld;

#[when("the pantry whose fields can fail by default is opened")]
fn when_pantry_opened(world: &mut ContainerWorld) {
    world.built.defaults.open_pantry();
}

#[then(
    "its shelf should be built by Default, its ledger opened by leaf_build's open, and its stock built from both"
)]
fn then_pantry_built(world: &mut ContainerWorld) {
    let pantry = world.built.defaults.pantry();
    let stock = pantry.get_stock();

    assert_eq!(pantry.get_shelf().jars, 0);
    assert_eq!(pantry.get_ledger().opened_by, "open");
    assert!(Arc::ptr_eq(&stock.shelf, &pantry.get_shelf()));
    assert!(Arc::ptr_eq(&stock.ledger, &pantry.get_ledger()));
}

#[then("an order taken from it should come from its stock")]
fn then_order_from_stock(world: &mut ContainerWorld) {
    let defaults = &world.built.defaults;
    let order = defaults
        .order()
        .as_ref()
        .expect("the order builds from the pantry's stock");

    assert!(Arc::ptr_eq(&order.stock, &defaults.pantry().get_stock()));
}

#[when(
    "the cellar whose ledger fails to open, by the leaf_build its field defaults name, is opened"
)]
fn when_cellar_opened(world: &mut ContainerWorld) {
    world.built.defaults.open_cellar();
}

#[then(
    "the error should say that snapfit could not build the field ledger of Cellar, because it is too damp"
)]
fn then_cellar_failed(world: &mut ContainerWorld) {
    let failure = world.built.defaults.failure();

    assert_eq!(
        failure.to_string(),
        "snapfit could not build the field `ledger` of `Cellar`"
    );
    assert_eq!(
        failure.source().map(ToString::to_string).as_deref(),
        Some("the cellar's ledger is too damp to open")
    );
}

#[when("the kitchen whose fields are async by default is opened")]
async fn when_kitchen_opened(world: &mut ContainerWorld) {
    world.built.defaults.open_kitchen().await;
}

#[then(
    "its oven should be heated by leaf_build's awaited heat, and its stove built from the oven and the recipe book built at once"
)]
fn then_kitchen_built(world: &mut ContainerWorld) {
    let kitchen = world.built.defaults.kitchen();
    let stove = kitchen.get_stove();

    assert_eq!(kitchen.get_oven().heated_by, "heat");
    assert_eq!(kitchen.get_book().recipes, 12);
    assert!(Arc::ptr_eq(&stove.oven, &kitchen.get_oven()));
    assert!(Arc::ptr_eq(&stove.book, &kitchen.get_book()));
}

#[when(
    "a session is opened from the console whose fields can fail by default and whose session names its error"
)]
fn when_session_opened(world: &mut ContainerWorld) {
    world.built.defaults.open_session();
}

#[then("the session's getter should return the session's own error type")]
fn then_session_error_typed(world: &mut ContainerWorld) {
    let session = world.built.defaults.session();

    assert!(matches!(session, Err(ConsoleSessionError::Session(Locked))));
}
