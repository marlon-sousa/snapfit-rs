use cucumber::{given, then};

use crate::dispatch_world::{ConverterField, Extension, LedgerField, RespelledPlace};
use crate::dispatched_containers::accounts::Accounts;
use crate::dispatched_containers::checked::CheckedAccounts;
use crate::dispatched_containers::chosen::{self, Backend};
use crate::dispatched_containers::conversions::Conversions;
use crate::dispatched_containers::ledgers::Ledger;
use crate::dispatched_containers::written_by_a_macro::PassedAccounts;
use crate::world::ContainerWorld;

#[given("a container whose fields hold a statically dispatched ledger")]
fn given_accounts(world: &mut ContainerWorld) {
    world.built.dispatch.accounts = Some(Accounts::new());
}

#[then(expr = "its {ledger_field} ledger should answer from {string}")]
fn then_field_answers_from(world: &mut ContainerWorld, field: LedgerField, expected: String) {
    assert_eq!(field.source(world.built.dispatch.accounts()), expected);
}

#[then(expr = "its books should read from {string}")]
fn then_books_read_from(world: &mut ContainerWorld, expected: String) {
    assert_eq!(
        world.built.dispatch.accounts().get_books().source(),
        expected
    );
}

#[then(expr = "a ledger built from {extension} extension should answer from {string}")]
fn then_built_ledger_answers(_world: &mut ContainerWorld, extension: Extension, expected: String) {
    assert_eq!(extension.ledger().source(), expected);
}

#[then(expr = "building the checked accounts should fail with {string}")]
fn then_checked_fails(_world: &mut ContainerWorld, expected: String) {
    let error = CheckedAccounts::try_new()
        .err()
        .expect("the remote ledger has no host, so building it must fail");
    assert_eq!(error.to_string(), expected);
}

#[then(
    expr = "a container a macro_rules! writes should answer from {string}, and its factory field from {string}"
)]
fn then_passed_answers(_world: &mut ContainerWorld, main: String, chosen: String) {
    let accounts = PassedAccounts::new();
    assert_eq!(accounts.get_main().source(), main);
    assert_eq!(accounts.get_chosen().source(), chosen);
}

#[given("a container whose converters a trait with two type arguments dispatches")]
fn given_conversions(world: &mut ContainerWorld) {
    world.built.dispatch.conversions = Some(Conversions::new());
}

#[then(expr = "its {converter_field} converter should turn {int} into {int}")]
fn then_converter_turns(
    world: &mut ContainerWorld,
    field: ConverterField,
    value: u8,
    expected: u16,
) {
    assert_eq!(
        field.convert(world.built.dispatch.conversions(), value),
        expected
    );
}

#[given(expr = "a container whose factories choose its ledgers from the setting {backend}")]
fn given_chosen(world: &mut ContainerWorld, backend: Backend) {
    world.built.dispatch.chosen = Some(chosen::start_with(backend));
}

#[then(expr = "its shared and its owned ledger should both answer from {string}")]
fn then_chosen_answer_from(world: &mut ContainerWorld, expected: String) {
    let chosen = world.built.dispatch.chosen();
    assert_eq!(chosen.get_shared().source(), expected);
    assert_eq!(chosen.get_owned().source(), expected);
}

#[then(expr = "the ledger it builds itself should answer from {string}")]
fn then_fixed_answers_from(world: &mut ContainerWorld, expected: String) {
    assert_eq!(world.built.dispatch.chosen().get_fixed().source(), expected);
}

#[then(
    expr = "a container that writes its implementation with and without self:: {respelled_place} should answer from {string}, as should a value built with of"
)]
fn then_respelled_answers(_world: &mut ContainerWorld, place: RespelledPlace, expected: String) {
    let (field, built) = place.sources();
    assert_eq!(field, expected);
    assert_eq!(built, expected);
}
