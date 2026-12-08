use std::error::Error;
use std::sync::Arc;

use cucumber::{given, then, when};

use crate::fallible_transient_containers::{ArchiveFull, VaultLocked};
use crate::world::ContainerWorld;

#[given("the console, whose session can fail, is built by new")]
fn given_console_built(world: &mut ContainerWorld) {
    world.built.transient_failures.open_console();
}

#[given("the vault is locked")]
fn given_vault_locked(world: &mut ContainerWorld) {
    world.built.transient_failures.console().get_vault().lock();
}

#[given("the archive is full")]
fn given_archive_full(world: &mut ContainerWorld) {
    world
        .built
        .transient_failures
        .console()
        .get_vault()
        .fill_archive();
}

#[when("two sessions are asked for while the vault is open")]
fn when_two_sessions_asked(world: &mut ContainerWorld) {
    world.built.transient_failures.ask_sessions(2);
}

#[when("a session is asked for")]
fn when_session_asked(world: &mut ContainerWorld) {
    world.built.transient_failures.ask_session();
}

#[when("a summary, built from a report built from a session, is asked for")]
fn when_summary_asked(world: &mut ContainerWorld) {
    world.built.transient_failures.ask_summary();
}

#[when("a transcript, built by a factory from a session, is asked for")]
fn when_transcript_asked(world: &mut ContainerWorld) {
    world.built.transient_failures.ask_transcript();
}

#[then("both sessions should be opened from the console's vault, one after the other")]
fn then_both_sessions_opened(world: &mut ContainerWorld) {
    let failures = &world.built.transient_failures;
    let vault = failures.console().get_vault();

    assert_eq!(failures.sessions().len(), 2);
    for session in failures.sessions() {
        assert!(Arc::ptr_eq(&session.vault, &vault));
    }
    assert_eq!(vault.events(), ["session opened", "session opened"]);
}

#[then(
    expr = "the transient's error should say that snapfit could not build the field {word} of Console"
)]
fn then_error_names_field(world: &mut ContainerWorld, field: String) {
    let failure = world.built.transient_failures.failure();

    assert_eq!(
        failure.to_string(),
        format!("snapfit could not build the field `{field}` of `Console`")
    );
    assert_eq!(failure.container(), "Console");
    assert_eq!(failure.field(), field);
}

#[then("its source should be the session's own error, saying that the vault is locked")]
fn then_source_is_vault_locked(world: &mut ContainerWorld) {
    let source = world.built.transient_failures.failure().source();

    assert_eq!(
        source.and_then(|source| source.downcast_ref::<VaultLocked>()),
        Some(&VaultLocked)
    );
    assert_eq!(
        source.map(ToString::to_string).as_deref(),
        Some("the vault is locked")
    );
}

#[then("its source should be the factory's own error, saying that the archive is full")]
fn then_source_is_archive_full(world: &mut ContainerWorld) {
    let source = world.built.transient_failures.failure().source();

    assert_eq!(
        source.and_then(|source| source.downcast_ref::<ArchiveFull>()),
        Some(&ArchiveFull)
    );
    assert_eq!(
        source.map(ToString::to_string).as_deref(),
        Some("the archive is full")
    );
}

#[then("the summary should hold a report built from a session opened from the console's vault")]
fn then_summary_holds_report(world: &mut ContainerWorld) {
    let failures = &world.built.transient_failures;

    assert!(Arc::ptr_eq(
        &failures.summary().report.session.vault,
        &failures.console().get_vault()
    ));
}

#[then("the vault should have recorded the session, then the report, then the summary")]
fn then_vault_recorded_chain(world: &mut ContainerWorld) {
    let vault = world.built.transient_failures.console().get_vault();

    assert_eq!(
        vault.events(),
        ["session opened", "report built", "summary built"]
    );
}

#[then("the vault should have recorded the session, then the factory's call")]
fn then_vault_recorded_factory(world: &mut ContainerWorld) {
    let failures = &world.built.transient_failures;

    assert!(failures.transcript().is_none());
    assert_eq!(
        failures.console().get_vault().events(),
        ["session opened", "transcript factory called"]
    );
}

#[then("the vault should have recorded nothing")]
fn then_vault_recorded_nothing(world: &mut ContainerWorld) {
    let vault = world.built.transient_failures.console().get_vault();

    assert!(vault.events().is_empty());
}

#[then(
    "downcasting the error to the archive's error should give the error back, still naming the field session of Console"
)]
fn then_downcast_to_another_type_gives_error_back(world: &mut ContainerWorld) {
    let failures = &mut world.built.transient_failures;
    let failure = failures.take_failure();

    let given_back = failure
        .downcast::<ArchiveFull>()
        .expect_err("the session failed with the vault's lock, not the archive's");

    assert_eq!(
        (given_back.container(), given_back.field()),
        ("Console", "session")
    );
    failures.put_back(given_back);
}

#[then("downcasting it to the session's own error should give the vault's lock back")]
fn then_downcast_gives_own_error(world: &mut ContainerWorld) {
    let failure = world.built.transient_failures.take_failure();

    assert_eq!(failure.downcast::<VaultLocked>().ok(), Some(VaultLocked));
}

#[then(
    "the transcript should hold the session its factory received, opened from the console's vault"
)]
fn then_transcript_holds_session(world: &mut ContainerWorld) {
    let failures = &world.built.transient_failures;
    let transcript = failures
        .transcript()
        .expect("the transcript must have been built before Then assertions");

    assert!(Arc::ptr_eq(
        &transcript.session.vault,
        &failures.console().get_vault()
    ));
    assert_eq!(
        failures.console().get_vault().events(),
        ["session opened", "transcript factory called"]
    );
}
