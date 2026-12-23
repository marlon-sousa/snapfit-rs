use darling::Error;
use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;
use crate::adapters::inbound::darling_models::ContainerAttrMeta;

fn unreadable_at_the_attribute(message: &str) -> Placed<ArgumentProblem> {
    Placed::new(
        Place::Attribute,
        ArgumentProblem::Unreadable(message.to_string()),
    )
}

fn all_refusals(
    (first, rest): (Placed<ArgumentProblem>, Vec<Placed<ArgumentProblem>>),
) -> Vec<Placed<ArgumentProblem>> {
    std::iter::once(first).chain(rest).collect()
}

#[rstest]
#[case::one_error(Error::unknown_field("mode"), &["Unknown field: `mode`"])]
#[case::two_errors(
    Error::multiple(vec![Error::unknown_field("mode"), Error::unknown_field("leaf_build")]),
    &["Unknown field: `mode`", "Unknown field: `leaf_build`"]
)]
#[case::two_errors_under_a_setting(
    Error::multiple(vec![Error::unknown_field("bogus"), Error::unknown_field("other")]).at("field_defaults"),
    &["Unknown field: `bogus` at field_defaults", "Unknown field: `other` at field_defaults"]
)]
fn each_error_darling_gives_is_a_refusal_of_its_own(
    #[case] error: Error,
    #[case] expected: &[&str],
) {
    let expected: Vec<_> = expected
        .iter()
        .copied()
        .map(unreadable_at_the_attribute)
        .collect();
    assert_eq!(all_refusals(darling_refusals(error)), expected);
}

fn container_refusals(tokens: TokenStream) -> Vec<String> {
    let unreadable = ContainerAttrMeta::from_tokens(tokens).unwrap_err();
    std::iter::once(unreadable.problem)
        .chain(unreadable.further)
        .map(message)
        .collect()
}

fn message(refusal: Placed<ArgumentProblem>) -> String {
    refusal.value.to_string()
}

const AVAILABLE: &str =
    "Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`";

#[rstest]
#[case::a_value_of_the_wrong_type_beside_an_unknown_name(
    quote!(introspection = 3, mode = "async"),
    vec!["Unexpected type `int` at introspection".to_string(), format!("Unknown field: `mode`. {AVAILABLE}")]
)]
#[case::two_unknown_names_beside_a_quoted_crate(
    quote!(mode = "async", crate = "snapfit", leaf_build = default),
    vec![format!("Unknown field: `mode`. {AVAILABLE}"), format!("Unknown field: `leaf_build`. {AVAILABLE}")]
)]
fn every_setting_darling_refuses_on_the_container_is_a_refusal_of_its_own(
    #[case] settings: TokenStream,
    #[case] expected: Vec<String>,
) {
    assert_eq!(container_refusals(settings), expected);
}
