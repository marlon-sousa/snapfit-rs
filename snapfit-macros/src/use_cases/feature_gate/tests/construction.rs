//! How the planned refusals treat the ways a value is built: factories,
//! builders and fallible construction.

use rstest::rstest;

use super::super::*;
use super::{features, planned};
use crate::domain::{Construction, Execution, Fallibility, Lifecycle};
use crate::test_support::{builder, container, dependency};

#[rstest]
#[case::a_factory(Construction::Factory, "build = factory on async dependency 'db'")]
#[case::a_builder(builder(), "build = builder on async dependency 'db'")]
fn an_async_field_built_by_a_factory_or_a_builder_is_planned(
    #[case] construction: Construction,
    #[case] expected: &str,
) {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async.into();
    db.construction = Some(construction);

    assert_eq!(
        features(&planned_refusals(&container(vec![db]))),
        [planned(expected)]
    );
}

#[test]
fn an_error_type_on_a_singleton_is_planned_and_on_a_transient_accepted() {
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible.into();
    config.error = Some(());
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible.into();
    request.error = Some(());

    assert_eq!(
        features(&planned_refusals(&container(vec![config, request]))),
        [planned("error = <Type> on singleton dependency 'config'")]
    );
}
