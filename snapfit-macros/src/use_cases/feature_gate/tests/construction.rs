//! How the gates treat the ways a value is built: factories, builders and
//! fallible construction.

use super::super::*;
use super::{features, planned, unstable};
use crate::domain::{Construction, Execution, Fallibility, Lifecycle};
use crate::test_support::{builder, container, dependency};

#[test]
fn an_async_factory_is_planned_on_every_build() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async;
    db.construction = Some(Construction::Factory);
    let async_factory = container(vec![db]);

    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&async_factory)),
        [planned("build = factory on async dependency 'db'")]
    );
    assert_eq!(
        features(&FeatureGate::Stable.refusals(&async_factory)),
        [
            planned("build = factory on async dependency 'db'"),
            unstable("async dependency 'db'"),
        ]
    );
}

#[test]
fn a_builder_passes_both_gates() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    let container = container(vec![exporter]);

    for gate in [FeatureGate::Stable, FeatureGate::Unstable] {
        assert!(gate.refusals(&container).is_empty(), "{gate:?}");
    }
}

#[test]
fn an_async_builder_is_planned_on_every_build() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    exporter.execution = Execution::Async;
    let async_builder = container(vec![exporter]);

    assert_eq!(
        features(&FeatureGate::Unstable.refusals(&async_builder)),
        [planned("build = builder on async dependency 'exporter'")]
    );
    assert_eq!(
        features(&FeatureGate::Stable.refusals(&async_builder)),
        [
            planned("build = builder on async dependency 'exporter'"),
            unstable("async dependency 'exporter'"),
        ]
    );
}

#[test]
fn a_fallible_transient_and_a_fallible_singleton_are_accepted_by_every_build() {
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible;
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible;
    let declared = container(vec![config, request]);

    assert!(FeatureGate::Unstable.refusals(&declared).is_empty());
    assert!(FeatureGate::Stable.refusals(&declared).is_empty());
}

#[test]
fn an_error_type_on_a_singleton_is_planned_on_every_build_and_on_a_transient_accepted() {
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible;
    config.error = Some(());
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible;
    request.error = Some(());
    let declared = container(vec![config, request]);

    for gate in [FeatureGate::Stable, FeatureGate::Unstable] {
        assert_eq!(
            features(&gate.refusals(&declared)),
            [planned("error = <Type> on singleton dependency 'config'")],
            "{gate:?}"
        );
    }
}
