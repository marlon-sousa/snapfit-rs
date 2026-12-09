//! How the gate treats the ways a value is built: factories, builders and
//! fallible construction.

use super::super::*;
use super::{features, planned};
use crate::domain::{Construction, Execution, Fallibility, Lifecycle};
use crate::test_support::{builder, container, dependency};

#[test]
fn an_async_factory_is_planned() {
    let mut db = dependency("db", &[]);
    db.execution = Execution::Async.into();
    db.construction = Some(Construction::Factory);

    assert_eq!(
        features(&planned_refusals(&container(vec![db]))),
        [planned("build = factory on async dependency 'db'")]
    );
}

#[test]
fn a_builder_is_accepted() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());

    assert!(planned_refusals(&container(vec![exporter])).is_empty());
}

#[test]
fn an_async_builder_is_planned() {
    let mut exporter = dependency("exporter", &[]);
    exporter.construction = Some(builder());
    exporter.execution = Execution::Async.into();

    assert_eq!(
        features(&planned_refusals(&container(vec![exporter]))),
        [planned("build = builder on async dependency 'exporter'")]
    );
}

#[test]
fn a_fallible_transient_and_a_fallible_singleton_are_accepted() {
    let mut request = dependency("request", &[]);
    request.lifecycle = Lifecycle::Transient;
    request.fallibility = Fallibility::Fallible.into();
    let mut config = dependency("config", &[]);
    config.fallibility = Fallibility::Fallible.into();

    assert!(planned_refusals(&container(vec![config, request])).is_empty());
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
