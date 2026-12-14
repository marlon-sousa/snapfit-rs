use compile_outcomes::{Diagnostic, Location, Outcome};
use cucumber::{given, then, when};

use crate::world::ContainerWorld;

#[given(expr = "an invalid container fixture {string}")]
fn given_invalid_container_fixture(world: &mut ContainerWorld, fixture_name: String) {
    world.select_fixture(fixture_name);
}

#[given(expr = "an invalid dispatched trait fixture {string}")]
fn given_invalid_dispatched_trait_fixture(world: &mut ContainerWorld, fixture_name: String) {
    world.select_fixture(fixture_name);
}

#[given("a newer snapfit library from another build sits beside the one the suite links to")]
fn given_stale_snapfit_library(world: &mut ContainerWorld) {
    world.plant_stale_library();
}

#[when("the fixture is compiled")]
fn when_fixture_is_compiled(world: &mut ContainerWorld) {
    world.compile_selected_fixture();
}

#[then(regex = r#"^compilation should fail with "(.*)"$"#)]
fn then_compilation_fails_with(world: &mut ContainerWorld, expected_error: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let reported = outcome
        .errors()
        .iter()
        .any(|error| error.message.contains(&expected_error));

    assert!(
        outcome.is_failed(),
        "Expected fixture '{fixture}' to fail compilation, but it compiled. Its warnings:\n{}",
        rendered(outcome)
    );
    assert!(
        reported,
        "Expected an error for fixture '{fixture}' to contain:\n  {expected_error}\nThe compiler said:\n{}",
        rendered(outcome)
    );
}

#[then(expr = "the compiler output should mention {string}")]
fn then_compiler_output_mentions(world: &mut ContainerWorld, wanted: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let said = rendered(outcome);
    assert!(
        said.contains(&wanted),
        "Expected the compiler to mention '{wanted}' for fixture '{fixture}'. The compiler said:\n{said}"
    );
}

#[then(expr = "the compiler output should not mention {string}")]
fn then_compiler_output_does_not_mention(world: &mut ContainerWorld, unwanted: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let said = rendered(outcome);
    assert!(
        !said.contains(&unwanted),
        "Expected the compiler not to mention '{unwanted}' for fixture '{fixture}'. The compiler said:\n{said}"
    );
}

#[then(expr = "every error should point at line {int} of the fixture")]
fn then_every_error_points_at_line(world: &mut ContainerWorld, line: usize) {
    let (fixture, outcome) = world.compiled_fixture();
    let file_name = format!("{fixture}.rs");
    assert!(
        outcome
            .errors()
            .iter()
            .all(|error| points_at(error, &file_name, line)),
        "Expected every error of fixture '{fixture}' to point at line {line}. The compiler said:\n{}",
        rendered(outcome)
    );
}

/// rustc 1.85, the minimum version, may still suggest an edit inside the
/// user's tokens at a span `located_at` them, where rustc 1.97 suggests none.
#[then(expr = "on rustc 1.{int} or newer, the compiler output should not mention {string}")]
fn then_newer_compiler_output_does_not_mention(
    world: &mut ContainerWorld,
    minor: u64,
    unwanted: String,
) {
    if rustc_minor() >= minor {
        then_compiler_output_does_not_mention(world, unwanted);
    }
}

/// Checks the count of errors only on rustc 1.<minor> or newer.
#[then(expr = "on rustc 1.{int} or newer, the compiler should report {int} errors")]
fn then_newer_compiler_reports_errors(world: &mut ContainerWorld, minor: u64, count: usize) {
    if rustc_minor() >= minor {
        then_compiler_reports_errors(world, count);
    }
}

/// Checks the count of errors only on a rustc older than 1.<minor>.
#[then(expr = "on rustc older than 1.{int}, the compiler should report {int} errors")]
fn then_older_compiler_reports_errors(world: &mut ContainerWorld, minor: u64, count: usize) {
    if rustc_minor() < minor {
        then_compiler_reports_errors(world, count);
    }
}

/// The minor version of the rustc that compiles the fixtures, such as 97
/// for rustc 1.97.1.
fn rustc_minor() -> u64 {
    rustc_version::version()
        .expect(
            "rustc -vV must run and print its release to learn which rustc compiles the fixtures",
        )
        .minor
}

#[then(expr = "the error should point at line {int} of the fixture")]
fn then_error_points_at_line(world: &mut ContainerWorld, line: usize) {
    let (fixture, outcome) = world.compiled_fixture();
    let file_name = format!("{fixture}.rs");
    let pointed = outcome
        .errors()
        .iter()
        .any(|error| points_at(error, &file_name, line));
    assert!(
        pointed,
        "Expected an error for fixture '{fixture}' to point at line {line} of {file_name}. The compiler said:\n{}",
        rendered(outcome)
    );
}

#[then(regex = r#"^the error at line (\d+) of the fixture should say "(.*)"$"#)]
fn then_error_at_line_says(world: &mut ContainerWorld, line: usize, expected_error: String) {
    let (fixture, outcome) = world.compiled_fixture();
    let file_name = format!("{fixture}.rs");
    let said = outcome
        .errors()
        .iter()
        .any(|error| says_at(error, &file_name, line, &expected_error));
    assert!(
        said,
        "Expected an error at line {line} of {file_name} to contain:\n  {expected_error}\nThe compiler said:\n{}",
        rendered(outcome)
    );
}

#[then(expr = "the compiler should report {int} errors")]
fn then_compiler_reports_errors(world: &mut ContainerWorld, count: usize) {
    let (fixture, outcome) = world.compiled_fixture();
    assert_eq!(
        outcome.errors().len(),
        count,
        "Expected the compiler to report {count} errors for fixture '{fixture}'. The compiler said:\n{}",
        rendered(outcome)
    );
}

/// Whether `diagnostic` points at `line` of `file_name` and its message holds `expected`.
pub(super) fn says_at(
    diagnostic: &Diagnostic,
    file_name: &str,
    line: usize,
    expected: &str,
) -> bool {
    points_at(diagnostic, file_name, line) && diagnostic.message.contains(expected)
}

fn points_at(diagnostic: &Diagnostic, file_name: &str, line: usize) -> bool {
    diagnostic
        .location
        .as_ref()
        .is_some_and(|location| is_at(location, file_name, line))
}

fn is_at(location: &Location, file_name: &str, line: usize) -> bool {
    location.line == line
        && location
            .file
            .file_name()
            .is_some_and(|name| name == file_name)
}

/// Every error and warning, as a terminal shows them.
pub(super) fn rendered(outcome: &Outcome) -> String {
    outcome
        .errors()
        .iter()
        .chain(outcome.warnings())
        .map(|diagnostic| diagnostic.rendered.as_str())
        .collect()
}
