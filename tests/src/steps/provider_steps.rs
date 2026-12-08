use std::sync::Arc;

use cucumber::{then, when};

use crate::provider_world::CartRead;
use crate::world::ContainerWorld;

fn assert_fresh_and_sharing(carts: [CartRead; 2]) {
    let [first, second] = carts;
    assert_ne!(first.id, second.id, "two carts were the same cart");
    assert!(
        first.shares_config && second.shares_config,
        "a cart did not hold the container's shop config"
    );
}

#[when("the shop whose checkout, declared first, lists the transient cart is opened")]
fn when_shop_opened(world: &mut ContainerWorld) {
    world.built.providers.open_shop();
}

#[then("every cart the checkout starts should be a new cart holding the container's shop config")]
fn then_checkout_starts_new_carts(world: &mut ContainerWorld) {
    assert_fresh_and_sharing(world.built.providers.checkout_carts());
}

#[then("the checkout should stay one singleton")]
fn then_checkout_is_a_singleton(world: &mut ContainerWorld) {
    let shop = world.built.providers.shop();
    assert!(Arc::ptr_eq(&shop.get_checkout(), &shop.get_checkout()));
}

#[then(
    "the cart provider the container hands out should make a new cart on every get, holding the container's shop config"
)]
fn then_container_provider_makes_new_carts(world: &mut ContainerWorld) {
    assert_fresh_and_sharing(world.built.providers.provided_carts());
}

#[then(
    "a clone of the cart provider moved into another thread should make a new cart there, and the provider kept here another, both holding the container's shop config"
)]
fn then_provider_works_on_another_thread(world: &mut ContainerWorld) {
    assert_fresh_and_sharing(world.built.providers.carts_from_two_threads());
}

#[then(expr = "the cart provider's Debug output should be {string}")]
fn then_provider_debug(world: &mut ContainerWorld, expected: String) {
    let provider = world.built.providers.shop().get_cart_provider();
    assert_eq!(format!("{provider:?}"), expected);
}

#[then(expr = "the checkout's Debug output should be {string}")]
fn then_checkout_debug(world: &mut ContainerWorld, expected: String) {
    let checkout = world.built.providers.shop().get_checkout();
    assert_eq!(format!("{checkout:?}"), expected);
}

#[when("the counters whose till is built by a factory and whose kiosk by a builder are opened")]
fn when_counters_opened(world: &mut ContainerWorld) {
    world.built.providers.open_counters();
}

#[then("the till's provider, from the factory's inputs, should make a new cart on every get")]
fn then_till_provider_makes_new_carts(world: &mut ContainerWorld) {
    let till = world.built.providers.counters().get_till();
    assert_ne!(till.carts.get().id, till.carts.get().id);
}

#[then("the kiosk's provider, from its builder's setter, should make a new cart on every get")]
fn then_kiosk_provider_makes_new_carts(world: &mut ContainerWorld) {
    let kiosk = world.built.providers.counters().get_kiosk();
    assert_ne!(kiosk.carts.get().id, kiosk.carts.get().id);
}

#[when(
    "the box office's counter, holding the provider of a ticket that can fail, sells a ticket, then sells again once the show is sold out"
)]
fn when_box_office_sells(world: &mut ContainerWorld) {
    world.built.providers.sell_until_sold_out();
}

#[then(
    expr = "the first sale should succeed, and the second should return a BuildError naming the ticket of BoxOffice, whose source says {string}"
)]
fn then_second_sale_fails(world: &mut ContainerWorld, source: String) {
    let sales = world.built.providers.sales();
    if let Err(error) = &sales.first {
        panic!("the first ticket was not issued: {error}");
    }
    let failure = &sales.sold_out;
    assert_eq!(failure.container(), "BoxOffice");
    assert_eq!(failure.field(), "ticket");
    assert_eq!(
        std::error::Error::source(failure).map(ToString::to_string),
        Some(source)
    );
}

#[when(
    "the box office's fields named like the provider getters of the ticket and the pass, and those providers, are each asked for a value while tickets remain"
)]
fn when_fields_named_like_providers_asked(world: &mut ContainerWorld) {
    world.built.providers.ask_fields_named_like_providers();
}

#[then(
    "every one of them should give its value, the fields named like provider getters through try_get"
)]
fn then_fields_named_like_providers_work(world: &mut ContainerWorld) {
    if let Err(error) = world.built.providers.named_like_providers() {
        panic!("a getter of the box office failed: {error}");
    }
}
