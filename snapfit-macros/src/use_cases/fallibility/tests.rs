use super::*;
use crate::test_support::{container, dependency, transient};

#[test]
fn a_container_can_fail_to_build_only_when_a_singleton_can() {
    let mut db = dependency("db", &["config"]);
    db.fallibility = Fallibility::Fallible.into();
    let infallible = container(vec![
        dependency("config", &[]),
        dependency("db", &["config"]),
    ]);
    let fallible = container(vec![dependency("config", &[]), db]);

    assert_eq!(container_fallibility(&infallible), Fallibility::Infallible);
    assert_eq!(container_fallibility(&fallible), Fallibility::Fallible);
}

#[test]
fn a_fallible_transient_leaves_the_container_infallible() {
    let mut session = transient("session", &["config"]);
    session.fallibility = Fallibility::Fallible.into();
    let declaration = container(vec![dependency("config", &[]), session]);

    assert_eq!(container_fallibility(&declaration), Fallibility::Infallible);
}
