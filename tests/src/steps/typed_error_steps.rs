use std::error::Error;
use std::sync::Arc;

use cucumber::{given, then, when};
use snapfit::BuildError;

use crate::typed_error_containers::{
    ArchiveFull, OpenFailed, TerminalArchiveError, TerminalReportError, TerminalSessionError,
};
use crate::typed_error_world::Failure;
use crate::world::ContainerWorld;

const REFUSED: OpenFailed = OpenFailed {
    sentence: "The server refused the password",
};

#[given("the terminal, whose session names the error it fails with, is built by new")]
fn given_terminal_built(world: &mut ContainerWorld) {
    world.built.typed_errors.open_terminal();
}

#[given("the server refuses the password")]
fn given_server_refuses(world: &mut ContainerWorld) {
    world
        .built
        .typed_errors
        .terminal()
        .get_server()
        .refuse_passwords();
}

#[given("the server's archive is full")]
fn given_archive_full(world: &mut ContainerWorld) {
    world
        .built
        .typed_errors
        .terminal()
        .get_server()
        .fill_archive();
}

#[given("the monitor is offline")]
fn given_monitor_offline(world: &mut ContainerWorld) {
    world
        .built
        .typed_errors
        .terminal()
        .get_server()
        .go_offline();
}

#[when("a session is asked for from the terminal")]
fn when_session_asked(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_session();
}

#[when("a report, built from a session, is asked for from the terminal")]
fn when_report_asked(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_report();
}

#[when("an archive, built by a factory from a session, is asked for from the terminal")]
fn when_archive_asked(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_archive();
}

#[when("an archive is asked for with ? in a function returning snapfit's error")]
fn when_archive_asked_with_question_mark(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_archive_with_question_mark();
}

#[when(
    "a dashboard, built from a session and a monitor whose error is a String, is asked for from the terminal"
)]
fn when_dashboard_asked(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_dashboard();
}

#[then("the error should be the session variant, holding the session's own error")]
fn then_session_variant(world: &mut ContainerWorld) {
    let Failure::Session(error) = world.built.typed_errors.failure() else {
        panic!("the session's getter must return its own enum");
    };
    // Exhaustive: a variant added to the session's chain stops this match.
    match error {
        TerminalSessionError::Session(failed) => assert_eq!(failed, &REFUSED),
    }
}

#[then(expr = "the session's own error should say {string}")]
fn then_session_error_says(world: &mut ContainerWorld, words: String) {
    let Failure::Session(TerminalSessionError::Session(failed)) =
        world.built.typed_errors.failure()
    else {
        panic!("the session's getter must return its own enum");
    };
    assert_eq!(failed.sentence, words);
}

#[then("the report's error should be the session variant, holding the session's own error")]
fn then_report_session_variant(world: &mut ContainerWorld) {
    let Failure::Report(error) = world.built.typed_errors.failure() else {
        panic!("the report's getter must return its own enum");
    };
    match error {
        TerminalReportError::Session(failed) => assert_eq!(failed, &REFUSED),
    }
}

#[then("the report should hold a session opened from the terminal's server")]
fn then_report_holds_session(world: &mut ContainerWorld) {
    let runs = &world.built.typed_errors;

    assert!(Arc::ptr_eq(
        &runs.report().session.server,
        &runs.terminal().get_server()
    ));
}

#[then(expr = "the archive's error should be the {word} variant, holding {}")]
fn then_archive_variant(world: &mut ContainerWorld, variant: String, _what: String) {
    let Failure::Archive(error) = world.built.typed_errors.failure() else {
        panic!("the archive's getter must return its own enum");
    };
    // Exhaustive, in construction order: the session, then the archive.
    let held = match error {
        TerminalArchiveError::Session(failed) => {
            assert_eq!(failed, &REFUSED);
            "session"
        }
        TerminalArchiveError::Archive(full) => {
            assert_eq!(full, &ArchiveFull);
            "archive"
        }
    };
    assert_eq!(held, variant);
}

#[then(expr = "the error should say that snapfit could not build the field {word} of Terminal")]
fn then_enum_says(world: &mut ContainerWorld, field: String) {
    let Failure::Archive(error) = world.built.typed_errors.failure() else {
        panic!("the archive's getter must return its own enum");
    };
    assert_eq!(
        error.to_string(),
        format!("snapfit could not build the field `{field}` of `Terminal`")
    );
}

#[then("its source should be the archive's own error")]
fn then_source_is_archive_full(world: &mut ContainerWorld) {
    let source = match world.built.typed_errors.failure() {
        Failure::Archive(error) => error.source(),
        Failure::Boxed(error) => error.source(),
        Failure::Session(_) | Failure::Report(_) => panic!("the archive must have failed"),
    };
    assert_eq!(
        source.and_then(|source| source.downcast_ref::<ArchiveFull>()),
        Some(&ArchiveFull)
    );
}

#[then(expr = "snapfit's error should name the field {word} of Terminal")]
fn then_build_error_names(world: &mut ContainerWorld, field: String) {
    let error = boxed(world.built.typed_errors.failure());

    assert_eq!(
        error.to_string(),
        format!("snapfit could not build the field `{field}` of `Terminal`")
    );
    assert_eq!(error.container(), "Terminal");
    assert_eq!(error.field(), field);
}

#[then(expr = "its source should say {string}")]
fn then_source_says(world: &mut ContainerWorld, words: String) {
    let source = boxed(world.built.typed_errors.failure()).source();

    assert_eq!(source.map(ToString::to_string), Some(words));
}

#[then("the archive's own error should be taken back from it by downcast")]
fn then_downcast(world: &mut ContainerWorld) {
    let Failure::Boxed(error) = world.built.typed_errors.take_failure() else {
        panic!("the function must return snapfit's error");
    };
    assert_eq!(error.downcast::<ArchiveFull>().ok(), Some(ArchiveFull));
}

fn boxed(failure: &Failure) -> &BuildError {
    let Failure::Boxed(error) = failure else {
        panic!("the getter must return snapfit's error");
    };
    error
}
