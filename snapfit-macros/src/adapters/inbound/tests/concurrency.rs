use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::*;
use crate::adapters::parsed_attribute;
use crate::domain::{Concurrency, ConcurrencySetting, SettingPlace};
use crate::test_support::{message_and_place, through_a_macro};

fn app() -> syn::ItemStruct {
    parse_quote! {
        struct App {
            #[singleton]
            config: Arc<Config>,
        }
    }
}

#[rstest]
#[case::left_out(quote!(), ConcurrencySetting::new(Concurrency::Sequential, None))]
#[case::off(
    quote!(concurrent_build = false),
    ConcurrencySetting::new(Concurrency::Sequential, Some(SettingPosition::new(0)))
)]
#[case::on_after_another_setting(
    quote!(crate = snapfit, concurrent_build = true),
    ConcurrencySetting::new(Concurrency::Concurrent, Some(SettingPosition::new(1)))
)]
fn concurrent_build_is_read_with_where_it_is_written(
    #[case] args: TokenStream,
    #[case] expected: ConcurrencySetting,
) {
    let container = parsed_attribute(args, &app()).unwrap();

    assert_eq!(container.concurrency, expected);
}

#[rstest]
#[case::bare(
    quote!(concurrent_build),
    "the setting 'concurrent_build' needs a value, such as concurrent_build = true"
)]
#[case::in_parentheses(
    quote!(concurrent_build(true)),
    "concurrent_build takes its value after '=', not in parentheses; write concurrent_build = true, or concurrent_build = false"
)]
#[case::in_square_brackets(
    quote!(concurrent_build[true]),
    "concurrent_build takes its value after '=', not in square brackets; write concurrent_build = true, or concurrent_build = false"
)]
#[case::in_braces(
    quote!(concurrent_build{true}),
    "concurrent_build takes its value after '=', not in braces; write concurrent_build = true, or concurrent_build = false"
)]
#[case::empty_square_brackets(
    quote!(concurrent_build[]),
    "concurrent_build takes its value after '=', not in square brackets; write concurrent_build = true, or concurrent_build = false"
)]
#[case::in_braces_through_a_macro(
    through_a_macro(quote!(concurrent_build{true})),
    "concurrent_build takes its value after '=', not in braces; write concurrent_build = true, or concurrent_build = false"
)]
#[case::quoted(
    quote!(concurrent_build = "true"),
    "concurrent_build takes true or false, not \"true\"; write concurrent_build = true, or concurrent_build = false"
)]
fn a_concurrent_build_that_is_not_a_boolean_is_refused_at_the_setting(
    #[case] args: TokenStream,
    #[case] message: &str,
) {
    let errors = parsed_attribute(args, &app()).unwrap_err();

    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();
    assert_eq!(
        refusals,
        [(
            message.to_owned(),
            Some(SettingPlace::Container(SettingPosition::new(0)))
        )]
    );
}

#[test]
fn concurrent_build_written_again_in_other_brackets_is_refused_at_each_copy() {
    let errors = parsed_attribute(
        quote!(concurrent_build[true], concurrent_build{true}),
        &app(),
    )
    .unwrap_err();

    let refusals: Vec<_> = errors.iter().map(message_and_place).collect();
    let at = |index| Some(SettingPlace::Container(SettingPosition::new(index)));
    let in_brackets = |brackets| {
        format!(
            "concurrent_build takes its value after '=', not in {brackets}; write concurrent_build = true, or concurrent_build = false"
        )
    };
    assert_eq!(
        refusals,
        [
            (in_brackets("square brackets"), at(0)),
            (
                "the setting 'concurrent_build' is written more than once; keep one".to_owned(),
                at(1)
            ),
            (in_brackets("braces"), at(1)),
        ]
    );
}
