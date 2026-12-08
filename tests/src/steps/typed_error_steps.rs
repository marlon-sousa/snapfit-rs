//! Steps that open the terminal, whose transients name their errors, and
//! match on the enums its getters return.

use std::sync::Arc;

use cucumber::{given, then, when};

use crate::typed_error_containers::{
    ArchiveFull, OpenFailed, RelaySessionError, TerminalArchiveError, TerminalReportError,
    TerminalSessionError,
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

#[when("a session is asked for from the session's provider")]
fn when_session_asked_from_provider(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_session_from_provider();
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

#[when(
    "a session is asked for from a container a macro declared, passing the error type as loose tokens, whose server refuses the password"
)]
fn when_relayed_session_asked(world: &mut ContainerWorld) {
    world.built.typed_errors.ask_relayed_session();
}

#[then(
    "the macro's container's error should be the session variant, holding the session's own error"
)]
fn then_relayed_session_variant(world: &mut ContainerWorld) {
    let Failure::Relayed(error) = world.built.typed_errors.failure() else {
        panic!("the relay's session getter must return its own enum");
    };
    match error {
        RelaySessionError::Session(failed) => assert_eq!(failed, &REFUSED),
    }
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

#[then(
    expr = "the archive's error should be the {word} variant, holding that field's own error, which says {string}"
)]
fn then_archive_variant(world: &mut ContainerWorld, variant: String, words: String) {
    let Failure::Archive(error) = world.built.typed_errors.failure() else {
        panic!("the archive's getter must return its own enum");
    };
    // Exhaustive, in construction order: the session, then the archive.
    let (held, said) = match error {
        TerminalArchiveError::Session(failed) => {
            assert_eq!(failed, &REFUSED);
            ("session", failed.to_string())
        }
        TerminalArchiveError::Archive(full) => {
            assert_eq!(full, &ArchiveFull);
            ("archive", full.to_string())
        }
    };
    assert_eq!(held, variant);
    assert_eq!(said, words);
}
