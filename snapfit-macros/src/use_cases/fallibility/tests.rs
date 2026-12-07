use super::*;
use crate::domain::Lifecycle;
use crate::test_support::{container, dependency};

#[test]
fn a_container_can_fail_to_build_only_when_a_singleton_can() {
    let mut db = dependency("db", &["config"]);
    db.fallibility = Fallibility::Fallible;
    let infallible = container(vec![
        dependency("config", &[]),
        dependency("db", &["config"]),
    ]);
    let fallible = container(vec![dependency("config", &[]), db]);

    assert_eq!(container_fallibility(&infallible), Fallibility::Infallible);
    assert_eq!(container_fallibility(&fallible), Fallibility::Fallible);
}

#[test]
fn a_fallible_transient_does_not_make_the_container_fallible() {
    let mut session = dependency("session", &["config"]);
    session.lifecycle = Lifecycle::Transient;
    session.fallibility = Fallibility::Fallible;
    let declared = container(vec![dependency("config", &[]), session]);

    assert_eq!(container_fallibility(&declared), Fallibility::Infallible);
}
