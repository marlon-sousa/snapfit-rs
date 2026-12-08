//! Steps of the front desk, whose transients take the guest being served
//! and reach fields that cannot pass that guest on through their providers.

use std::thread;

use cucumber::{then, when};

use crate::provider_containers::front_desk::{Booking, Guest, Visitor};
use crate::world::ContainerWorld;

#[when(
    "the front desk, whose greeting, room key and check-in take the guest being served, is opened"
)]
fn when_front_desk_opened(world: &mut ContainerWorld) {
    world.built.providers.open_front_desk();
}

#[then(
    expr = "the concierge, built once, should welcome the guest {string} with the greeting {string} and the key of room {int}"
)]
fn then_concierge_welcomes(world: &mut ContainerWorld, name: String, text: String, room: u16) {
    let guest = Guest { name: name.leak() };
    let (greeting, key) = world
        .built
        .providers
        .front_desk()
        .get_concierge()
        .welcome(&guest);
    assert_eq!((greeting.text, key.room), (text, room));
}

#[then(
    expr = "the bellhop, whose getter takes no guest, should greet the guest {string} with {string}"
)]
fn then_bellhop_greets(world: &mut ContainerWorld, name: String, text: String) {
    let guest = Guest { name: name.leak() };
    let bellhop = world.built.providers.front_desk().get_bellhop();
    assert_eq!(bellhop.greet(&guest).text, text);
}

#[then(
    expr = "the usher, given the visitor {string}, should greet that visitor with {string} through the greeting's provider"
)]
fn then_usher_greets(world: &mut ContainerWorld, name: String, text: String) {
    let visitor: Visitor = Guest { name: name.leak() };
    let usher = world.built.providers.front_desk().get_usher(&visitor);
    assert_eq!(usher.greet(&visitor).text, text);
}

#[then(
    expr = "the greeting provider the container hands out should greet the guest {string} with {string} on every get"
)]
fn then_greeting_provider_greets(world: &mut ContainerWorld, name: String, text: String) {
    let guest = Guest { name: name.leak() };
    let provider = world.built.providers.front_desk().get_greeting_provider();
    assert_eq!(
        [provider.get(&guest).text, provider.get(&guest).text],
        [text.clone(), text]
    );
}

#[then(
    expr = "the bellhop should check in the guest {string}, and a guest with no name should get a BuildError naming the check_in of FrontDesk, whose source says {string}"
)]
fn then_bellhop_checks_in(world: &mut ContainerWorld, name: String, source: String) {
    let bellhop = world.built.providers.front_desk().get_bellhop();
    let guest = Guest {
        name: name.clone().leak(),
    };
    match bellhop.check_in(&guest) {
        Ok(check_in) => assert_eq!(check_in.guest, name),
        Err(error) => panic!("the guest was not checked in: {error}"),
    }
    let failure = bellhop
        .check_in(&Guest { name: "" })
        .err()
        .expect("a guest with no name must fail to check in");
    assert_eq!(failure.container(), "FrontDesk");
    assert_eq!(failure.field(), "check_in");
    assert_eq!(
        std::error::Error::source(&failure).map(ToString::to_string),
        Some(source)
    );
}

#[then(
    expr = "the confirmation's factory, given a booking of {int} nights for the guest {string}, should greet that guest through the greeting's provider: {string}"
)]
fn then_confirmation_greets(world: &mut ContainerWorld, nights: u8, name: String, text: String) {
    let booking = Booking {
        guest: Guest { name: name.leak() },
        nights,
    };
    let confirmation = world
        .built
        .providers
        .front_desk()
        .get_confirmation(&booking);
    assert_eq!(confirmation.text, text);
}

#[then(
    expr = "a clone of the greeting provider moved into another thread should greet the guest {string} there with {string}"
)]
fn then_greeting_provider_on_another_thread(
    world: &mut ContainerWorld,
    name: String,
    text: String,
) {
    let moved = world
        .built
        .providers
        .front_desk()
        .get_greeting_provider()
        .clone();
    let guest = Guest { name: name.leak() };
    let greeting = thread::spawn(move || moved.get(&guest).text)
        .join()
        .expect("the thread greeting the guest must not panic");
    assert_eq!(greeting, text);
}
