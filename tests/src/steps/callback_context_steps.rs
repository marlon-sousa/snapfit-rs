//! Steps of the scenarios whose context is a callback, borrowed as a trait
//! object or owned in a box.

use std::error::Error;

use cucumber::{then, when};

use crate::context_containers::callbacks::EmptyName;
use crate::world::ContainerWorld;

fn in_capitals(name: &str) -> String {
    name.to_uppercase()
}

fn nothing(_: &str) -> String {
    String::new()
}

#[when("the greeting desk is opened")]
fn when_greeting_desk_opened(world: &mut ContainerWorld) {
    world.built.contexts.open_greeting_desk();
}

#[then(
    expr = "the welcome got with a callback that writes names in capitals should greet with {string} and show the banner {string}"
)]
fn then_welcome_in_capitals(world: &mut ContainerWorld, greeting: String, banner: String) {
    let welcome = world
        .built
        .contexts
        .greeting_desk()
        .get_welcome(&in_capitals);
    assert_eq!(welcome.greeting.text, greeting);
    assert_eq!(welcome.banner.text, banner);
}

#[then(
    expr = "the farewell got with a boxed callback that writes names in capitals should read {string}"
)]
fn then_farewell_in_capitals(world: &mut ContainerWorld, farewell: String) {
    let desk = world.built.contexts.greeting_desk();
    let got = desk.get_farewell(Box::new(|name: &str| name.to_uppercase()));
    assert_eq!(got.text, farewell);
}

#[then(
    expr = "trying to get the signature with a callback that writes names in capitals should give {string}"
)]
fn then_signature_in_capitals(world: &mut ContainerWorld, signature: String) {
    let desk = world.built.contexts.greeting_desk();
    let got = desk
        .try_get_signature(&in_capitals)
        .expect("a name in capitals is not empty");
    assert_eq!(got.text, signature);
}

#[then(
    "trying to get the signature with a callback that writes nothing should fail with the factory's own error"
)]
fn then_signature_fails(world: &mut ContainerWorld) {
    let desk = world.built.contexts.greeting_desk();
    let Err(failure) = desk.try_get_signature(&nothing) else {
        panic!("an empty name must fail");
    };
    let source = failure.source();
    assert!(
        source
            .and_then(|source| source.downcast_ref::<EmptyName>())
            .is_some(),
        "the source is not the factory's error: {failure}"
    );
}

#[then(
    "trying to get the letter with a callback that writes nothing should fail with its signature factory's own error"
)]
fn then_letter_fails(world: &mut ContainerWorld) {
    let desk = world.built.contexts.greeting_desk();
    let Err(failure) = desk.try_get_letter(&nothing) else {
        panic!("an empty name must fail");
    };
    assert!(
        failure
            .source()
            .and_then(|source| source.downcast_ref::<EmptyName>())
            .is_some(),
        "the source is not the factory's error: {failure}"
    );
}

#[then(
    expr = "trying to get the letter with a callback that writes names in capitals should give one signed {string}"
)]
fn then_letter_signed(world: &mut ContainerWorld, signature: String) {
    let desk = world.built.contexts.greeting_desk();
    let letter = desk
        .try_get_letter(&in_capitals)
        .expect("a name in capitals is not empty");
    assert_eq!(letter.signature.text, signature);
}

#[then(
    expr = "the toast got with a callback that binds its own lifetime and writes names in capitals should read {string}"
)]
fn then_toast_in_capitals(world: &mut ContainerWorld, toast: String) {
    let got = world.built.contexts.greeting_desk().get_toast(&in_capitals);
    assert_eq!(got.text, toast);
}

#[then(
    expr = "the toast got with a callback that binds its own raw lifetime and writes names in capitals should read {string}"
)]
fn then_raw_toast_in_capitals(world: &mut ContainerWorld, toast: String) {
    let got = world
        .built
        .contexts
        .greeting_desk()
        .get_raw_toast(&in_capitals);
    assert_eq!(got.text, toast);
}
