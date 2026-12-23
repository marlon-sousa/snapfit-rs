//! Tests: a setting written in a shape it does not take is refused beside
//! the container's other problems.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{compile_errors, container_attribute};

#[test]
fn introspection_in_brackets_written_again_is_planned_and_its_copy_refused_for_both() {
    let errors = compile_errors(&container_attribute(
        quote!(introspection{true}, introspection[false]),
        quote! {
            pub struct App {
                #[singleton]
                config: Arc<Config>,
            }
        },
    ));

    assert_eq!(
        errors,
        [
            "#[container(introspection = true)] is planned for a future version of snapfit and is not implemented yet",
            "the setting 'introspection' is written more than once; keep one",
            "introspection takes its value after '=', not in square brackets; write introspection = false, or leave introspection out",
        ]
    );
}

#[test]
fn crate_in_parentheses_and_after_an_equals_sign_written_twice_is_refused_at_each_copy_and_as_written_again()
 {
    let errors = compile_errors(&container_attribute(
        quote!(crate(snapfit) = snapfit, crate(snapfit) = snapfit),
        quote! {
            pub struct App {
                #[singleton]
                config: Arc<Config>,
            }
        },
    ));

    assert_eq!(
        errors,
        [CRATE_IN_PARENTHESES, CRATE_IN_PARENTHESES, CRATE_AGAIN]
    );
}

const CRATE_IN_PARENTHESES: &str = "'crate(snapfit) = snapfit' writes its value both in parentheses and after an equals sign; write it once, after the equals sign";
const CRATE_AGAIN: &str = "the setting 'crate' is written more than once; keep one";

#[rstest]
#[case::a_shape_then_a_setting_that_reads(quote!(crate(snapfit) = snapfit, crate = snapfit))]
#[case::a_setting_that_reads_then_a_shape(quote!(crate = snapfit, crate(snapfit) = snapfit))]
fn a_setting_written_again_beside_a_shape_is_refused_as_written_again(#[case] args: TokenStream) {
    let errors = compile_errors(&container_attribute(args, one_singleton()));

    assert_eq!(errors, [CRATE_IN_PARENTHESES, CRATE_AGAIN]);
}

#[rstest]
#[case::on_the_container(quote!(foo[a] = b, foo = c), CONTAINER_SETTINGS)]
#[case::after_it_on_the_container(quote!(foo = c, foo[a] = b), CONTAINER_SETTINGS)]
#[case::in_field_defaults(
    quote!(field_defaults(foo[a] = b, foo = c)),
    "`async`, `fallible`, `leaf_build`"
)]
fn a_setting_no_list_knows_written_again_beside_a_shape_is_refused_once_by_name(
    #[case] args: TokenStream,
    #[case] available: &str,
) {
    let errors = compile_errors(&container_attribute(args, one_singleton()));

    assert_eq!(
        errors,
        [
            FOO_IN_BRACKETS.to_owned(),
            format!("Unknown field: `foo`. Available values: {available}")
        ]
    );
}

const FOO_IN_BRACKETS: &str = "'foo[a] = b' writes its value both in square brackets and after an equals sign; write it once, after the equals sign";
const CONTAINER_SETTINGS: &str =
    "`concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`";

fn one_singleton() -> TokenStream {
    quote! {
        pub struct App {
            #[singleton]
            config: Arc<Config>,
        }
    }
}

const ASYNC_IN_BRACKETS: &str = "'async[true] = true' writes its value both in square brackets and after an equals sign; write it once, after the equals sign";

#[rstest]
#[case::async_in_field_defaults(
    quote!(field_defaults(async[true] = true, async = true)),
    vec![ASYNC_IN_BRACKETS, "the setting 'async' is written more than once; keep one"]
)]
#[case::fallible_in_field_defaults(
    quote!(field_defaults(fallible = true, fallible{x} = y)),
    vec![
        "'fallible{x} = y' writes its value both in braces and after an equals sign; write it once, after the equals sign",
        "the setting 'fallible' is written more than once; keep one"
    ]
)]
#[case::a_raw_word(
    quote!(r#introspection(false) = false, introspection = false),
    vec![
        "'introspection(false) = false' writes its value both in parentheses and after an equals sign; write it once, after the equals sign",
        "the setting 'introspection' is written more than once; keep one"
    ]
)]
#[case::field_defaults(
    quote!(field_defaults(fallible = true) = x, field_defaults(fallible = maybe)),
    vec![
        "'field_defaults(fallible = true) = x' writes field_defaults both in parentheses and after an equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)",
        "the setting 'field_defaults' is written more than once; keep one",
        "fallible takes true or false, not maybe; write fallible = true, or fallible = false"
    ]
)]
fn a_container_setting_written_again_beside_a_shape_is_refused_as_written_again(
    #[case] args: TokenStream,
    #[case] expected: Vec<&str>,
) {
    let errors = compile_errors(&container_attribute(args, one_singleton()));

    assert_eq!(errors, expected);
}

#[rstest]
#[case::shape_first(quote!(#[singleton(async[true] = true, async = true)] config: Arc<Config>))]
#[case::shape_after(quote!(#[singleton(async = true, async[true] = true)] config: Arc<Config>))]
fn async_written_again_beside_a_shape_on_a_field_is_refused_as_written_again(
    #[case] field: TokenStream,
) {
    let errors = compile_errors(&container_attribute(
        quote!(),
        quote!(pub struct App { #field }),
    ));

    assert_eq!(
        errors,
        [
            format!("field 'config': {ASYNC_IN_BRACKETS}"),
            "field 'config': the setting 'async' is written more than once; keep one".to_owned()
        ]
    );
}
