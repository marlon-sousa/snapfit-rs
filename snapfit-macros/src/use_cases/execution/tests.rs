use rstest::rstest;

use super::*;
use crate::domain::Lifecycle;
use crate::test_support;

/// `config`, `db` and `cache`, of which `async_singletons` are async
/// singletons and `async_transients` async transients.
fn container(async_singletons: &[&str], async_transients: &[&str]) -> ContainerDeclaration<(), ()> {
    test_support::container(
        ["config", "db", "cache"]
            .into_iter()
            .map(|name| declared(name, async_singletons, async_transients))
            .collect(),
    )
}

fn declared(
    name: &str,
    async_singletons: &[&str],
    async_transients: &[&str],
) -> DependencyDeclaration<()> {
    let mut dependency = test_support::dependency(name, &[]);
    if async_singletons.contains(&name) {
        dependency.execution = Execution::Async.into();
    }
    if async_transients.contains(&name) {
        dependency.execution = Execution::Async.into();
        dependency.lifecycle = Lifecycle::Transient;
    }
    dependency
}

#[rstest]
#[case::nothing_async(&[], &[], Execution::Sync)]
#[case::one_async_singleton(&["db"], &[], Execution::Async)]
#[case::every_singleton_async(&["config", "db", "cache"], &[], Execution::Async)]
#[case::only_an_async_transient(&[], &["cache"], Execution::Sync)]
#[case::an_async_singleton_beside_an_async_transient(&["db"], &["cache"], Execution::Async)]
fn a_container_is_async_exactly_when_one_of_its_singletons_is(
    #[case] async_singletons: &[&str],
    #[case] async_transients: &[&str],
    #[case] expected: Execution,
) {
    assert_eq!(
        container_execution(&container(async_singletons, async_transients)),
        expected
    );
}
