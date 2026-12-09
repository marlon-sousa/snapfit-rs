//! Steps that open the harbour, whose transients are awaited, and check that
//! each awaited get builds a new value.

use std::sync::Arc;

use cucumber::{then, when};

use crate::async_transient_containers::defaulted::Note;
use crate::async_transient_containers::{HarbourTicketError, Refused, ServerChoice};
use crate::async_transient_world::SessionRead;
use crate::world::ContainerWorld;

fn is_refused(failure: &Option<HarbourTicketError>) -> bool {
    matches!(failure, Some(HarbourTicketError::Ticket(Refused)))
}

fn assert_fresh_and_sharing(sessions: [SessionRead; 2]) {
    let [first, second] = sessions;
    assert_ne!(first.id, second.id, "two sessions were the same session");
    assert!(
        first.shares_vault && second.shares_vault,
        "a session did not hold the container's vault"
    );
}

#[when("the harbour, whose transient session is built by an async new, is opened with new()")]
fn when_harbour_opened(world: &mut ContainerWorld) {
    world.built.async_transients.open_harbour();
}

#[then("two awaited sessions should be different sessions holding the container's vault")]
async fn then_sessions_are_fresh(world: &mut ContainerWorld) {
    let runs = &world.built.async_transients;
    let harbour = runs.harbour();
    let first = harbour.get_session().await;
    let second = harbour.get_session().await;
    assert_fresh_and_sharing([runs.read(&first), runs.read(&second)]);
}

#[then(
    "an awaited transcript and one from its awaited provider should hold different sessions holding the container's vault"
)]
async fn then_transcripts_are_fresh(world: &mut ContainerWorld) {
    let runs = &world.built.async_transients;
    let harbour = runs.harbour();
    let first = harbour.get_transcript().await;
    let second = harbour.get_transcript_provider().get().await;
    assert_fresh_and_sharing([runs.read(&first.session), runs.read(&second.session)]);
}

#[then(
    "the terminal, built once, should open a new session holding the container's vault on every awaited open"
)]
async fn then_terminal_opens_sessions(world: &mut ContainerWorld) {
    let runs = &world.built.async_transients;
    let harbour = runs.harbour();
    assert!(
        Arc::ptr_eq(&harbour.get_terminal(), &harbour.get_terminal()),
        "the getter handed out two different terminals"
    );
    let terminal = harbour.get_terminal();
    let first = terminal.open().await;
    let second = terminal.open().await;
    assert_fresh_and_sharing([runs.read(&first), runs.read(&second)]);
}

#[then(
    "a clone of the session provider awaited in a task on another thread should make a new session there, and the provider kept here another, both holding the container's vault"
)]
async fn then_provider_works_in_a_task(world: &mut ContainerWorld) {
    assert_fresh_and_sharing(world.built.async_transients.sessions_from_a_task().await);
}

#[then(expr = "the awaited connection for the server {string} should be logged in to {string}")]
async fn then_connection_logs_in(world: &mut ContainerWorld, server: String, expected: String) {
    let server: &'static str = server.leak();
    let choice = ServerChoice { server };
    let harbour = world.built.async_transients.harbour();
    let connection = harbour.get_connection(&choice).await;
    let from_provider = harbour.get_connection_provider().get(&choice).await;
    assert_eq!(connection.login.server, expected);
    assert_eq!(from_provider.login.server, expected);
}

#[then("the awaited try_get of the ticket and its provider's get should each issue a new ticket")]
async fn then_tickets_are_issued(world: &mut ContainerWorld) {
    let harbour = world.built.async_transients.harbour();
    let first = harbour.try_get_ticket().await.map(|ticket| ticket.id);
    let second = harbour
        .get_ticket_provider()
        .get()
        .await
        .map(|ticket| ticket.id);
    assert!(
        matches!((&first, &second), (Ok(first), Ok(second)) if first != second),
        "the getter and the provider did not issue two new tickets: got {first:?} and {second:?}"
    );
}

#[then(
    "once the vault is locked, the awaited try_get of the ticket and its provider's get should each fail with the Ticket variant holding Refused"
)]
async fn then_locked_tickets_fail(world: &mut ContainerWorld) {
    let harbour = world.built.async_transients.harbour();
    harbour.get_vault().lock();
    let failures = [
        harbour.try_get_ticket().await.err(),
        harbour.get_ticket_provider().get().await.err(),
    ];
    assert!(
        failures.iter().all(is_refused),
        "a ticket did not fail with the Ticket variant holding Refused: got {failures:?}"
    );
}

#[when("the dock, whose field_defaults say async = true, is opened with new()")]
fn when_dock_opened(world: &mut ContainerWorld) {
    world.built.async_transients.open_dock();
}

#[then(
    "its berth, async by the default, and its log, which says async = false but receives a fresh berth, should be awaited through their getters and providers, and its note, which says async = false, built at once, each berth holding the container's quay"
)]
async fn then_dock_follows_its_defaults(world: &mut ContainerWorld) {
    let dock = world.built.async_transients.dock();
    let quay = dock.get_quay();
    let berths = [
        dock.get_berth().await,
        dock.get_berth_provider().get().await,
        dock.get_log().await.berth,
        dock.get_log_provider().get().await.berth,
    ];
    let _note: Note = dock.get_note();
    let _from_provider: Note = dock.get_note_provider().get();
    let held = berths
        .each_ref()
        .map(|berth| Arc::ptr_eq(&berth.quay, &quay));
    assert_eq!(
        held, [true; 4],
        "whether the berth from the getter, the provider, the log's getter and the log's provider each held the container's quay"
    );
}
