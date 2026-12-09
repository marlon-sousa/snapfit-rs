use std::sync::Arc;

use cucumber::{given, then};

use crate::world::{ContainerWorld, ScenarioBlueprint};

#[given("a container where a transient price list feeds a transient quote and a singleton catalog")]
fn given_layered_container(world: &mut ContainerWorld) {
    world.select(ScenarioBlueprint::LayeredShop);
}

#[then("every quote should get its own fresh price list")]
fn then_quotes_get_fresh_price_lists(world: &mut ContainerWorld) {
    let container = world.layered_shop();
    let first = container.get_quote().prices.id;
    let second = container.get_quote().prices.id;
    assert_ne!(
        first, second,
        "Expected a fresh PriceList inside every Quote"
    );
}

#[then("the catalog, built once, should make a fresh price list through its provider every time")]
fn then_catalog_makes_fresh_price_lists(world: &mut ContainerWorld) {
    let container = world.layered_shop();
    let catalog = container.get_catalog();
    assert!(Arc::ptr_eq(&catalog, &container.get_catalog()));
    assert_ne!(catalog.price_list().id, catalog.price_list().id);
}

#[then(expr = "the trait-object notifier made by its factory should send through {string}")]
fn then_notifier_uses_channel(world: &mut ContainerWorld, channel: String) {
    let container = world.layered_shop();
    assert_eq!(container.get_notifier().channel(), channel);
}
