use std::sync::Arc;

use cucumber::{then, when};

use crate::transient_containers::tellers::Teller;
use crate::world::ContainerWorld;

#[when("the shop whose transient cart depends on the shop config is opened")]
fn when_cart_shop_opened(world: &mut ContainerWorld) {
    world.built.transients.open_cart_shop();
}

#[then("two carts should be different instances")]
fn then_carts_differ(world: &mut ContainerWorld) {
    let shop = world.built.transients.cart_shop();
    assert_ne!(
        shop.get_cart().id,
        shop.get_cart().id,
        "Expected a fresh Cart on every get_cart()"
    );
}

#[then("both carts should reference the shop's config")]
fn then_carts_share_config(world: &mut ContainerWorld) {
    let shop = world.built.transients.cart_shop();
    let config = shop.get_config();
    assert!(Arc::ptr_eq(&config, &shop.get_cart().config));
    assert!(Arc::ptr_eq(&config, &shop.get_cart().config));
}

#[when(
    "the shop whose transient auth session is built by a factory from the shop config is opened"
)]
fn when_session_shop_opened(world: &mut ContainerWorld) {
    world.built.transients.open_session_shop();
}

#[then("every auth session should be built again by the factory from the shop's config")]
fn then_sessions_built_by_factory(world: &mut ContainerWorld) {
    let shop = world.built.transients.session_shop();
    let [first, second] = [shop.get_session(), shop.get_session()];
    assert_ne!(
        first.id, second.id,
        "Expected a fresh AuthSession on every get"
    );
    assert_eq!(first.realm, "Northwind-auth");
    assert!(Arc::ptr_eq(&first.config, &shop.get_config()));
    assert!(Arc::ptr_eq(&second.config, &shop.get_config()));
}

#[when("the ticket desks are opened")]
fn when_ticket_desks_opened(world: &mut ContainerWorld) {
    world.built.transients.open_ticket_desks();
}

#[then(expr = "every {word} ticket should be a new one, made by its {word}")]
fn then_ticket_is_fresh(world: &mut ContainerWorld, field: String, made_by: String) {
    let [first, second] = world.built.transients.two_tickets(&field);
    assert_ne!(
        first.number, second.number,
        "Expected a new {field} ticket on every get"
    );
    assert_eq!([first.made_by, second.made_by], [made_by.as_str(); 2]);
}

#[then("every receipt should hold a new ticket of its own")]
fn then_receipts_hold_fresh_tickets(world: &mut ContainerWorld) {
    let desk = world.built.transients.ticket_desk();
    let [first, second] = [desk.get_receipt(), desk.get_receipt()];
    assert_ne!(first.ticket.number, second.ticket.number);
    assert_eq!(first.ticket.made_by, "constructor");
}

#[when("the bank whose transient tellers name their implementations is opened")]
fn when_bank_opened(world: &mut ContainerWorld) {
    world.built.transients.open_bank();
}

#[then(expr = "every {word} teller should be a new {word}")]
fn then_teller_is_fresh(world: &mut ContainerWorld, field: String, kind: String) {
    let bank = world.built.transients.bank();
    let tellers: [(u32, &'static str); 2] = [(); 2].map(|()| match field.as_str() {
        "clerk" => {
            let teller = bank.get_clerk();
            (teller.number(), teller.kind())
        }
        "machine" => {
            let teller = bank.get_machine();
            (teller.number(), teller.kind())
        }
        "dynamic" => {
            let teller = bank.get_dynamic();
            (teller.number(), teller.kind())
        }
        other => panic!("the bank has no teller field named {other}"),
    });
    assert_ne!(
        tellers[0].0, tellers[1].0,
        "Expected a new {field} teller on every get"
    );
    assert_eq!([tellers[0].1, tellers[1].1], [kind.as_str(); 2]);
}
