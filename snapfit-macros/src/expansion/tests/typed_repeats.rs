//! Tests: a setting whose value is a type, written again beside a copy
//! refused in its shape, keeps its own words at the field's attribute.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{compile_errors, container_attribute};

const IMPLEMENTATIONS_AGAIN: &str = "field 'db': implementations is given more than once; list every type in one implementations setting";
const CONTEXT_AGAIN: &str =
    "field 'report': context is given more than once; give the field one context";
const ERROR_AGAIN: &str =
    "field 'report': error is given more than once; give the field one error type";

#[rstest]
#[case::implementation(
    quote!(#[singleton(implementation = Pg, implementation[Pg] = Pg)] db: Arc<dyn Db>),
    vec![
        "field 'db': 'implementation[Pg] = Pg' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
        "field 'db': implementation is given more than once; give the field one type to build"
    ]
)]
#[case::context_after_a_shape(
    quote!(#[transient(context[Config] = Config, context = Config)] report: Report),
    vec![
        "field 'report': 'context[Config] = Config' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
        CONTEXT_AGAIN
    ]
)]
#[case::context_twice_beside_a_shape(
    quote!(#[transient(context = Config, context[Config] = Config, context = Config)] report: Report),
    vec![
        "field 'report': 'context[Config] = Config' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
        CONTEXT_AGAIN
    ]
)]
fn a_setting_whose_value_is_a_type_written_again_beside_a_shape_keeps_its_own_words(
    #[case] field: TokenStream,
    #[case] expected: Vec<&str>,
) {
    let errors = compile_errors(&container_attribute(
        quote!(),
        quote!(pub struct App { #field }),
    ));

    assert_eq!(errors, expected);
}

#[rstest]
#[case::implementations_beside_a_shape(
    quote!(#[singleton(build = factory, implementations = [Pg], implementations[Pg] = [Pg])] db: Arc<dyn Db>),
    vec!["field 'db': 'implementations[Pg] = [Pg]' writes its value both in square brackets and after an equals sign; write it once, after the equals sign", IMPLEMENTATIONS_AGAIN]
)]
#[case::two_shapes_of_implementations(
    quote!(#[singleton(implementations[Pg] = [Pg], implementations{Pg} = [Pg])] db: Arc<dyn Db>),
    vec!["field 'db': 'implementations[Pg] = [Pg]' writes its value both in square brackets and after an equals sign; write it once, after the equals sign", "field 'db': 'implementations{Pg} = [Pg]' writes its value both in braces and after an equals sign; write it once, after the equals sign", IMPLEMENTATIONS_AGAIN]
)]
#[case::implementations_beside_implementation(
    quote!(#[singleton(implementation = Pg, implementations[Pg] = [Pg])] db: Arc<dyn Db>),
    vec!["field 'db': 'implementations[Pg] = [Pg]' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"]
)]
#[case::implementation_beside_implementations(
    quote!(#[singleton(implementations = [Pg], implementation[Pg] = Pg)] db: Arc<dyn Db>),
    vec!["field 'db': 'implementation[Pg] = Pg' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"]
)]
#[case::error(
    quote!(#[transient(error[E] = E, error = E, fallible = true)] report: Config),
    vec!["field 'report': 'error[E] = E' writes its value both in square brackets and after an equals sign; write it once, after the equals sign", ERROR_AGAIN]
)]
#[case::several_at_once(
    quote!(#[transient(context[Config] = Config, error[E] = E, context = Config, error = E)] report: Report),
    vec![
        "field 'report': 'context[Config] = Config' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
        "field 'report': 'error[E] = E' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
        CONTEXT_AGAIN,
        ERROR_AGAIN
    ]
)]
fn each_setting_whose_value_is_a_type_counts_its_own_copies_beside_shapes(
    #[case] field: TokenStream,
    #[case] expected: Vec<&str>,
) {
    let errors = compile_errors(&container_attribute(
        quote!(),
        quote!(pub struct App { #field }),
    ));

    assert_eq!(errors, expected);
}
