use rstest::rstest;

use super::*;
use crate::domain::{Construction, Constructor, Execution, Fallibility};
use crate::test_support::dependency;

#[test]
fn a_leaf_is_a_field_with_no_deps_and_no_build_of_its_own() {
    assert!(is_leaf(&dependency("config", &[])));

    assert!(!is_leaf(&dependency("db", &["config"])));

    let mut own_build = dependency("config", &[]);
    own_build.construction = Some(Construction::Constructor(Constructor::New));
    assert!(!is_leaf(&own_build));
}

#[rstest]
#[case::awaited(Execution::Async, Fallibility::Infallible)]
#[case::fallible(Execution::Sync, Fallibility::Fallible)]
fn an_async_or_fallible_field_is_a_leaf_too(
    #[case] execution: Execution,
    #[case] fallibility: Fallibility,
) {
    let mut leaf = dependency("config", &[]);
    leaf.execution = execution.into();
    leaf.fallibility = fallibility.into();
    assert!(is_leaf(&leaf));
}
