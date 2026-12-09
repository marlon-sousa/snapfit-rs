use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use rstest::rstest;
use syn::parse_quote;

use super::super::parse_field;
use crate::domain::{Execution, FieldSetting};
use crate::test_support::through_a_macro;

/// The field `db` with `settings` in its `#[singleton(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[singleton(#settings)] db: Database)
}

fn messages(settings: TokenStream) -> Vec<String> {
    parse_field(&field(settings))
        .unwrap_err()
        .into_iter()
        .map(|error| error.to_string())
        .collect()
}

#[rstest]
#[case::left_out(quote!(), FieldSetting::Unwritten)]
#[case::false_(quote!(async = false), Execution::Sync.into())]
#[case::false_through_a_macro({ let no = through_a_macro(quote!(false)); quote!(async = #no) }, Execution::Sync.into())]
#[case::true_(quote!(async = true), Execution::Async.into())]
#[case::true_through_a_macro({ let yes = through_a_macro(quote!(true)); quote!(async = #yes) }, Execution::Async.into())]
#[case::beside_fallible(quote!(fallible = true, async = true), Execution::Async.into())]
fn async_is_read_as_the_boolean_it_is_given_and_unwritten_when_left_out(
    #[case] settings: TokenStream,
    #[case] expected: FieldSetting<Execution>,
) {
    let dependency = parse_field(&field(settings)).unwrap();

    assert_eq!(dependency.execution, expected);
}

#[rstest]
#[case::bare(
    quote!(async),
    "field 'db': async needs a value; write async = true to have the container await what builds the field, or leave async out"
)]
#[case::quoted(
    quote!(async = "true"),
    "field 'db': async takes true or false, not \"true\"; write async = true, or async = false"
)]
#[case::a_number(
    quote!(async = 1),
    "field 'db': async takes true or false, not 1; write async = true, or async = false"
)]
#[case::in_parentheses(
    quote!(async(true)),
    "field 'db': async takes its value after '=', not in parentheses; write async = true, or async = false"
)]
fn async_without_a_boolean_is_refused_at_the_field_asking_for_one(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(settings), [expected]);
}

#[test]
fn only_an_async_field_keeps_its_async_word_for_the_span_of_its_await() {
    let awaited = parse_field(&field(quote!(async = true))).unwrap();
    let at_once = parse_field(&field(quote!(async = false))).unwrap();

    assert_eq!(awaited.syntax.asynchrony, Some(format_ident!("async")));
    assert_eq!(at_once.syntax.asynchrony, None);
}

#[test]
fn async_given_twice_is_refused_in_snapfit_s_words() {
    let errors = messages(quote!(async = true, async = false));

    assert_eq!(
        errors,
        ["field 'db': the setting 'async' is written more than once; keep one"]
    );
}

#[test]
fn a_bare_async_is_reported_with_the_field_s_other_problems() {
    let errors = messages(quote!(async, fallible, build = factroy));

    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors.iter().any(|error| error.contains("factroy")));
    assert!(
        errors
            .iter()
            .any(|error| error.contains("async needs a value"))
    );
    assert!(
        errors
            .iter()
            .any(|error| error.contains("fallible needs a value"))
    );
}
