use std::sync::Arc;

use cucumber::{then, when};

use crate::async_containers::AsyncShopContainer;
use crate::async_containers::bank::BankContainer;
use crate::tasks::spawn;
use crate::world::ContainerWorld;

#[when("the async shop, whose gateway connects asynchronously, is built")]
async fn when_shop_built(world: &mut ContainerWorld) {
    world.asynchronous.build_shop().await;
}

#[then("the order service should use the connected gateway")]
fn then_orders_use_connected_gateway(world: &mut ContainerWorld) {
    let shop = world.asynchronous.shop();
    let gateway = shop.get_gateway();

    assert_eq!(gateway.connected_to, "Northwind");
    assert!(
        Arc::ptr_eq(&gateway, &shop.get_orders().gateway_ref()),
        "Expected OrderService to hold the container's gateway singleton"
    );
}

#[then("the gateway getter should return the same singleton every time")]
fn then_gateway_is_singleton(world: &mut ContainerWorld) {
    let shop = world.asynchronous.shop();
    assert!(Arc::ptr_eq(&shop.get_gateway(), &shop.get_gateway()));
}

#[then("every payment should be a new one, made through the connected gateway")]
fn then_payments_are_fresh(world: &mut ContainerWorld) {
    let shop = world.asynchronous.shop();
    let [first, second] = [shop.get_payment(), shop.get_payment()];

    assert_ne!(first.id, second.id, "Expected a fresh Payment on every get");
    assert!(Arc::ptr_eq(&first.gateway, &shop.get_gateway()));
    assert!(Arc::ptr_eq(&second.gateway, &shop.get_gateway()));
}

#[when("the future of the async shop's new is moved to another thread and awaited there")]
fn when_shop_built_on_another_thread(world: &mut ContainerWorld) {
    let future = AsyncShopContainer::new();
    let built = spawn(future)
        .join()
        .expect("the thread that builds the shop does not panic");
    world.asynchronous.keep_shop(built);
}

#[when("the async office is built")]
async fn when_office_built(world: &mut ContainerWorld) {
    world.asynchronous.build_office().await;
}

#[then(
    "its clock should be built by its awaited new, its vault and its mailer by their awaited implementations, and its journal at once"
)]
fn then_office_is_built_every_way(world: &mut ContainerWorld) {
    use crate::async_containers::office::Mailer;

    let office = world.asynchronous.office();

    assert_eq!(office.get_clock().zone, "UTC");
    assert_eq!(office.get_vault().kind(), "remote");
    assert_eq!(office.get_mailer().via(), "smtp");
    assert_eq!(office.get_journal().via(), "log");
}

#[when(
    "the future of the async bank's try_new, whose vaults name their implementations, is moved to another thread and awaited there"
)]
fn when_bank_built_on_another_thread(world: &mut ContainerWorld) {
    let built = spawn(BankContainer::try_new())
        .join()
        .expect("the thread that builds the bank does not panic")
        .expect("the bank's safe vault opens");
    world.asynchronous.keep_bank(built);
}

#[then(
    "its teller should read the remote vault its builder awaited, the safe vault its fallible new awaited, a cache its transient awaited, and a ledger by its alias and by its name without its lifetime"
)]
async fn then_bank_holds_each_implementation(world: &mut ContainerWorld) {
    let teller = world.asynchronous.bank().get_teller().await;

    assert_eq!(
        teller.kinds,
        ["remote", "safe", "cache", "ledger", "ledger"]
    );
}

#[when("the async kiosk, whose terminal connects, is built by try_new")]
async fn when_kiosk_built(world: &mut ContainerWorld) {
    world.asynchronous.build_kiosk().await;
}

#[then(expr = "its terminal should be connected to {string}")]
fn then_kiosk_terminal_connected(world: &mut ContainerWorld, till: String) {
    assert_eq!(world.asynchronous.kiosk().get_terminal().till, till);
}

#[when("the async kiosk, whose terminal fails to connect, is built by try_new")]
async fn when_offline_kiosk_built(world: &mut ContainerWorld) {
    world.asynchronous.build_offline_kiosk().await;
}

#[then(
    expr = "try_new should return a BuildError naming the field {string} of {string}, whose source says {string}"
)]
fn then_kiosk_failure_names_the_terminal(
    world: &mut ContainerWorld,
    field: String,
    container: String,
    message: String,
) {
    let failure = world.asynchronous.kiosk_failure();

    assert_eq!(failure.container(), container);
    assert_eq!(failure.field(), field);
    assert_eq!(
        std::error::Error::source(failure).map(ToString::to_string),
        Some(message)
    );
}
