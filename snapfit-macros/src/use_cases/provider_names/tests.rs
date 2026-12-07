use super::*;
use crate::domain::Fallibility;
use crate::test_support::{container, dependency, name, transient};

fn clash(dependency: &str, transient: &str) -> DomainError {
    DeclarationProblem::ProviderGetterTaken {
        dependency: name(dependency),
        transient: name(transient),
    }
    .into()
}

#[test]
fn a_field_whose_getter_is_a_transient_s_provider_getter_is_refused_at_that_field() {
    let declaration = container(vec![
        transient("cart", &[]),
        dependency("cart_provider", &[]),
    ]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("cart_provider", "cart")]
    );
}

#[test]
fn a_transient_whose_getter_is_another_transient_s_provider_getter_is_refused() {
    let declaration = container(vec![
        transient("cart", &[]),
        transient("cart_provider", &[]),
    ]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("cart_provider", "cart")]
    );
}

#[test]
fn raw_identifiers_clash_by_the_getters_they_give() {
    let declaration = container(vec![
        transient("r#type", &[]),
        dependency("type_provider", &[]),
    ]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("type_provider", "r#type")]
    );
}

#[test]
fn a_fallible_transient_s_try_get_clashes_with_no_provider_getter() {
    let mut fallible = transient("cart_provider", &[]);
    fallible.fallibility = Fallibility::Fallible;
    let declaration = container(vec![transient("cart", &[]), fallible]);

    assert!(provider_getter_clashes(&declaration).is_empty());
}

#[test]
fn a_fallible_singleton_keeps_get_and_clashes() {
    let mut fallible = dependency("cart_provider", &[]);
    fallible.fallibility = Fallibility::Fallible;
    let declaration = container(vec![transient("cart", &[]), fallible]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("cart_provider", "cart")]
    );
}

#[test]
fn a_singleton_s_name_gives_no_provider_getter() {
    let declaration = container(vec![
        dependency("cart", &[]),
        dependency("cart_provider", &[]),
    ]);

    assert!(provider_getter_clashes(&declaration).is_empty());
}

#[test]
fn a_transient_that_fails_through_its_chain_has_try_get_and_clashes_with_no_provider_getter() {
    let mut session = transient("session", &[]);
    session.fallibility = Fallibility::Fallible;
    let declaration = container(vec![
        transient("cart", &[]),
        session,
        transient("middle", &["session"]),
        transient("cart_provider", &["middle"]),
    ]);

    assert!(provider_getter_clashes(&declaration).is_empty());
}

#[test]
fn a_transient_listing_a_fallible_singleton_keeps_get_and_clashes() {
    let mut vault = dependency("vault", &[]);
    vault.fallibility = Fallibility::Fallible;
    let declaration = container(vec![
        transient("cart", &[]),
        vault,
        transient("cart_provider", &["vault"]),
    ]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("cart_provider", "cart")]
    );
}

#[test]
fn a_cycle_of_transients_ends_the_walk_and_keeps_get() {
    let declaration = container(vec![
        transient("cart", &[]),
        transient("cart_provider", &["loop_back"]),
        transient("loop_back", &["cart_provider"]),
    ]);

    assert_eq!(
        provider_getter_clashes(&declaration),
        [clash("cart_provider", "cart")]
    );
}

#[test]
fn a_transient_listing_an_unknown_name_is_not_refused_for_a_clash_its_chain_cannot_tell() {
    let declaration = container(vec![
        transient("cart", &[]),
        transient("cart_provider", &["sesion"]),
    ]);

    assert!(provider_getter_clashes(&declaration).is_empty());
}
