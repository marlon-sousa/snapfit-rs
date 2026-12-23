//! Steps that lint a fixture with clippy and judge what it reported.

use cucumber::{given, then, when};

use super::compile_fail_steps::{rendered, says_at};
use crate::fixture_outcomes::CrateEdition;
use crate::world::ContainerWorld;

#[given(expr = "a container fixture {string} for clippy")]
fn given_clippy_fixture(world: &mut ContainerWorld, fixture_name: String) {
    world.select_fixture(fixture_name);
}

#[given(expr = "a dispatched trait fixture {string} for clippy")]
fn given_dispatched_trait_clippy_fixture(world: &mut ContainerWorld, fixture_name: String) {
    world.select_fixture(fixture_name);
}

#[given(expr = "a fixture {string} of a crate that depends on snapfit only under the name di")]
fn given_renamed_dependency_fixture(world: &mut ContainerWorld, fixture_name: String) {
    world.select_fixture(fixture_name);
}

#[when("that crate is linted with clippy")]
fn when_renamed_fixture_is_linted(world: &mut ContainerWorld) {
    world.lint_selected_renamed_fixture();
}

#[when("the fixture is linted with clippy")]
fn when_fixture_is_linted(world: &mut ContainerWorld) {
    world.lint_selected_fixture();
}

#[when(expr = "the fixture is linted with clippy in edition {edition}")]
fn when_fixture_is_linted_in_edition(world: &mut ContainerWorld, edition: CrateEdition) {
    world.lint_selected_fixture_in_edition(edition);
}

#[then("clippy should report no warning")]
fn then_clippy_reports_no_warning(world: &mut ContainerWorld) {
    let (fixture, outcome) = world.compiled_fixture();
    assert!(
        outcome.is_compiled() && outcome.warnings().is_empty(),
        "Expected clippy to report nothing for fixture '{fixture}'. It said:\n{}",
        rendered(outcome)
    );
}

#[then(expr = "clippy should report one warning, at line {int}, saying {string}")]
fn then_clippy_reports_one_warning(world: &mut ContainerWorld, line: usize, expected: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let file_name = format!("{fixture}.rs");
    assert!(
        outcome.is_compiled()
            && matches!(outcome.warnings(), [warning] if says_at(warning, &file_name, line, &expected)),
        "Expected clippy to report one warning, at line {line} of {file_name}, saying:\n  {expected}\nIt said:\n{}",
        rendered(outcome)
    );
}

#[then(expr = "clippy should warn at line {int}, saying {string}")]
fn then_clippy_warns_at(world: &mut ContainerWorld, line: usize, expected: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let file_name = format!("{fixture}.rs");
    assert!(
        outcome
            .warnings()
            .iter()
            .any(|warning| says_at(warning, &file_name, line, &expected)),
        "Expected clippy to warn at line {line} of {file_name}, saying:\n  {expected}\nIt said:\n{}",
        rendered(outcome)
    );
}

#[then(expr = "clippy should report {int} warnings")]
fn then_clippy_reports_that_many_warnings(world: &mut ContainerWorld, count: usize) {
    let (fixture, outcome) = world.compiled_fixture();
    assert!(
        outcome.is_compiled() && outcome.warnings().len() == count,
        "Expected clippy to report {count} warnings for fixture '{fixture}'. It said:\n{}",
        rendered(outcome)
    );
}
