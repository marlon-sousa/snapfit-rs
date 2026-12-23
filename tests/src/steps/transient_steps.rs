//! Steps that open the containers with transient fields and check that each
//! get builds a new value.

use std::collections::BTreeSet;
use std::sync::Arc;

use cucumber::{then, when};

use crate::transient_containers::tellers::TellerKind;
use crate::transient_containers::tickets::{LeafDesk, Maker};
use crate::transient_world::{TellerField, TicketField};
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

#[then(expr = "every {ticket_field} ticket should be a new one, made by its {maker}")]
fn then_ticket_is_fresh(world: &mut ContainerWorld, field: TicketField, made_by: Maker) {
    let runs = &world.built.transients;
    let [first, second] = [runs.ticket(field), runs.ticket(field)];
    assert_ne!(
        first.number, second.number,
        "Expected a new {field:?} ticket on every get"
    );
    assert_eq!([first.made_by, second.made_by], [made_by; 2]);
}

#[then("the leaf desk, whose one field is a transient, should take no memory")]
fn then_leaf_desk_is_empty(_world: &mut ContainerWorld) {
    assert_eq!(std::mem::size_of::<LeafDesk>(), 0);
}

#[then("every receipt should hold a new ticket of its own")]
fn then_receipts_hold_fresh_tickets(world: &mut ContainerWorld) {
    let desk = world.built.transients.ticket_desk();
    let [first, second] = [desk.get_receipt(), desk.get_receipt()];
    assert_ne!(first.ticket.number, second.ticket.number);
    assert_eq!(first.ticket.made_by, Maker::Constructor);
}

#[when("the bank whose transient tellers name their implementations is opened")]
fn when_bank_opened(world: &mut ContainerWorld) {
    world.built.transients.open_bank();
}

#[then(expr = "every {teller_field} teller should be a new {teller_kind}")]
fn then_teller_is_fresh(world: &mut ContainerWorld, field: TellerField, kind: TellerKind) {
    let runs = &world.built.transients;
    let [(first, first_kind), (second, second_kind)] = [runs.serve(field), runs.serve(field)];
    assert_ne!(
        first, second,
        "Expected a new {field:?} teller on every get"
    );
    assert_eq!([first_kind, second_kind], [kind; 2]);
}

#[when("the kiosk whose transients are typed through type macros is opened")]
fn when_kiosk_opened(world: &mut ContainerWorld) {
    world.built.transients.open_kiosk();
}

#[then(
    "every pass, from its getter, its provider or a visit, should be a new one, and every vault the remote one"
)]
fn then_kiosk_builds_fresh_values(world: &mut ContainerWorld) {
    let kiosk = world.built.transients.kiosk();
    let numbers = [
        kiosk.get_pass().number,
        kiosk.get_pass_provider().get().number,
        kiosk.get_visit().pass.number,
        kiosk.get_visit_provider().get().pass.number,
    ];
    assert_eq!(
        numbers.iter().collect::<BTreeSet<_>>().len(),
        numbers.len(),
        "Expected a new pass at every place, got {numbers:?}"
    );
    assert_eq!(
        [
            kiosk.get_vault().name(),
            kiosk.get_vault_provider().get().name(),
            kiosk.get_visit().vault.name(),
            kiosk.get_visit_provider().get().vault.name(),
        ],
        ["remote"; 4]
    );
}
