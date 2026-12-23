use rstest::rstest;

use super::*;
use crate::domain::{
    ConcurrencySetting, ContainerName, Execution, Lifecycle, SettingPlace, SettingPosition,
};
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
        db.execution = Execution::Async.into();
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

#[rstest]
#[case::at_the_setting_when_its_place_is_known(
    Some(SettingPosition::new(1)),
    nothing_to_build().at_setting(SettingPlace::Container(SettingPosition::new(1)))
)]
#[case::at_the_container_when_its_place_is_unknown(None, nothing_to_build())]
fn concurrent_build_with_no_async_field_is_refused(
    #[case] position: Option<SettingPosition>,
    #[case] refusal: DomainError,
) {
    assert_eq!(
        container_concurrency(&container(Concurrency::Concurrent, position, None)),
        Err(refusal)
    );
}
