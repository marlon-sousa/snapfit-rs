//! Steps whose check depends on the rustc that compiles the fixtures, for
//! diagnostics that rustc 1.85, the minimum version, writes differently.

use cucumber::then;

use super::{
    then_compiler_output_does_not_mention, then_compiler_reports_errors, then_error_at_line_says,
};
use crate::world::ContainerWorld;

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

/// The minor version of the rustc that compiles the fixtures, such as 97
/// for rustc 1.97.1.
fn rustc_minor() -> u64 {
    rustc_version::version()
        .expect(
            "rustc -vV must run and print its release to learn which rustc compiles the fixtures",
        )
        .minor
}

/// rustc 1.85, the minimum version, may report an error it raises inside a
/// type macro once more, at `#[container]`, where rustc 1.97 does not.
#[then(expr = "the compiler should report {int} errors, or {int} on rustc older than 1.{int}")]
fn then_compiler_reports_errors_by_version(
    world: &mut ContainerWorld,
    count: usize,
    older_count: usize,
    minor: u64,
) {
    let expected = if rustc_minor() >= minor {
        count
    } else {
        older_count
    };
    then_compiler_reports_errors(world, expected);
}

#[then(
    regex = r#"^on rustc older than 1\.(\d+), the error at line (\d+) of the fixture should say "(.*)"$"#
)]
fn then_older_error_at_line_says(
    world: &mut ContainerWorld,
    minor: u64,
    line: usize,
    expected_error: String,
) {
    if rustc_minor() < minor {
        then_error_at_line_says(world, line, expected_error);
    }
}

#[then(
    regex = r#"^on rustc 1\.(\d+) or newer, the error at line (\d+) of the fixture should say "(.*)"$"#
)]
fn then_newer_error_at_line_says(
    world: &mut ContainerWorld,
    minor: u64,
    line: usize,
    expected_error: String,
) {
    if rustc_minor() >= minor {
        then_error_at_line_says(world, line, expected_error);
    }
}
