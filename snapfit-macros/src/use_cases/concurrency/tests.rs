use rstest::rstest;

use super::*;
use crate::domain::{ConcurrencySetting, ContainerName, Execution, Lifecycle, SettingPosition};
use crate::test_support;

/// `config` and `db`, with `db` declared `async_lifecycle` and async when
/// it is given, under `concurrency` written at `position`.
fn container(
    concurrency: Concurrency,
    position: Option<SettingPosition>,
    async_lifecycle: Option<Lifecycle>,
) -> ContainerDeclaration<(), ()> {
    let mut db = test_support::dependency("db", &["config"]);
    if let Some(lifecycle) = async_lifecycle {
        db.lifecycle = lifecycle;
        db.execution = Execution::Async;
    }
    let mut container = test_support::container(vec![test_support::dependency("config", &[]), db]);
    container.concurrency = ConcurrencySetting::new(concurrency, position);
    container
}

fn nothing_to_build() -> DomainError {
    AsyncProblem::NothingToBuildConcurrently(ContainerName::new("App").unwrap()).into()
}

#[rstest]
#[case::sequential_with_nothing_async(Concurrency::Sequential, None)]
#[case::sequential_with_an_async_singleton(Concurrency::Sequential, Some(Lifecycle::Singleton))]
#[case::concurrent_with_an_async_singleton(Concurrency::Concurrent, Some(Lifecycle::Singleton))]
#[case::concurrent_with_an_async_transient_only(
    Concurrency::Concurrent,
    Some(Lifecycle::Transient)
)]
fn a_container_builds_as_its_setting_asks_when_it_can(
    #[case] concurrency: Concurrency,
    #[case] async_lifecycle: Option<Lifecycle>,
) {
    assert_eq!(
        container_concurrency(&container(concurrency, None, async_lifecycle)),
        Ok(concurrency)
    );
}

#[test]
fn concurrent_build_with_no_async_field_is_refused_at_the_setting() {
    let position = SettingPosition::new(1);

    let refusal = container_concurrency(&container(Concurrency::Concurrent, Some(position), None));

    assert_eq!(
        refusal,
        Err(nothing_to_build().at_setting(SettingPlace::Container(position)))
    );
}

#[test]
fn concurrent_build_with_no_async_field_is_refused_at_the_container_when_its_place_is_unknown() {
    let refusal = container_concurrency(&container(Concurrency::Concurrent, None, None));

    assert_eq!(refusal, Err(nothing_to_build()));
}
