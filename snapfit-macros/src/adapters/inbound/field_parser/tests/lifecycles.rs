//! Tests: a field with several lifecycle attributes is refused beside
//! every problem of each of them, read on its own.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::parsed_field;
use crate::domain::{LifecyclePosition, SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

const SEVERAL: &str = "field 'd' has both #[singleton] and #[transient]; keep one";
const SINGLETONS: &str = "field 'd' has #[singleton] more than once; keep one";
const TRANSIENTS: &str = "field 'd' has #[transient] more than once; keep one";
const FALLIBLE_MAYBE: &str = "field 'd': fallible takes true or false, not maybe; write fallible = true, or fallible = false";
const ASYNC_IN_PARENTHESES: &str = "field 'd': async takes its value after '=', not in parentheses; write async = true, or async = false";

/// Each error's words, and the setting or the attribute it points at.
fn messages(attributes: TokenStream) -> Vec<(String, Option<SettingPlace>)> {
    let field: syn::Field = syn::parse_quote!(#attributes d: D);
    let errors = parsed_field(&field).unwrap_err();
    errors.iter().map(message_and_place).collect()
}

/// The field's lifecycle attribute at `attribute`, and at `setting` in it
/// when there is one.
fn at(attribute: usize, setting: Option<usize>) -> Option<SettingPlace> {
    Some(SettingPlace::Lifecycle {
        attribute: LifecyclePosition(attribute),
        setting: setting.map(SettingPosition),
    })
}

fn a_setting_through_a_macro() -> TokenStream {
    let setting = through_a_macro(quote!(async(true)));
    quote!(#[singleton(#setting)] #[transient])
}

#[rstest]
#[case::without_settings(quote!(#[singleton] #[transient]), vec![(SEVERAL, None)])]
#[case::empty_parentheses(quote!(#[singleton()] #[transient()]), vec![(SEVERAL, None)])]
#[case::transient_first(quote!(#[transient] #[singleton]), vec![(SEVERAL, None)])]
#[case::raw_words(quote!(#[r#singleton] #[r#transient]), vec![(SEVERAL, None)])]
#[case::singleton_twice(quote!(#[singleton] #[singleton]), vec![(SINGLETONS, None)])]
#[case::singleton_twice_once_raw(quote!(#[singleton] #[r#singleton]), vec![(SINGLETONS, None)])]
#[case::transient_three_times(quote!(#[transient] #[transient] #[transient]), vec![(TRANSIENTS, None)])]
#[case::singleton_twice_beside_transient(quote!(#[singleton] #[singleton] #[transient]), vec![(SEVERAL, None)])]
#[case::in_brackets_and_braces(
    quote!(#[singleton[build = default]] #[transient{build = default}]),
    vec![
        (SEVERAL, None),
        ("field 'd': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]", at(0, None)),
        ("field 'd': snapfit's attributes take their settings in parentheses, not in braces; write #[transient(build = default)]", at(1, None)),
    ],
)]
#[case::a_value_in_parentheses(
    quote!(#[singleton(async(true))] #[transient(build = default)]),
    vec![(SEVERAL, None), (ASYNC_IN_PARENTHESES, at(0, None))],
)]
#[case::the_same_mistake_in_both(
    quote!(#[singleton(async(true))] #[singleton(async(true))]),
    vec![(SINGLETONS, None), (ASYNC_IN_PARENTHESES, at(0, None)), (ASYNC_IN_PARENTHESES, at(1, None))],
)]
#[case::a_value_after_equals(
    quote!(#[singleton = "x"] #[transient(build = default)]),
    vec![(SEVERAL, None), ("field 'd': snapfit's attributes take their settings in parentheses, not after '='", at(0, None))],
)]
#[case::a_setting_written_again_in_each(
    quote!(#[singleton(build = default, build = default)] #[transient(async = true, async = true)]),
    vec![
        (SEVERAL, None),
        ("field 'd': the setting 'build' is written more than once; keep one", at(0, Some(1))),
        ("field 'd': the setting 'async' is written more than once; keep one", at(1, Some(1))),
    ],
)]
#[case::three_attributes(
    quote!(#[singleton(bogus = 1)] #[transient] #[singleton(fallible = maybe)]),
    vec![
        (SEVERAL, None),
        ("field 'd': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`", at(0, None)),
        (FALLIBLE_MAYBE, at(2, None)),
    ],
)]
#[case::a_setting_read_from_an_attribute_that_does_not_read(
    quote!(#[singleton] #[transient(bogus = 1, fallible = maybe)]),
    vec![
        (SEVERAL, None),
        ("field 'd': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`", at(1, None)),
        (FALLIBLE_MAYBE, at(1, Some(1))),
    ],
)]
#[case::a_context_on_each(
    quote!(#[singleton(context = Ctx)] #[transient(context = &mut Ctx, fallible = maybe)]),
    vec![(SEVERAL, None), (FALLIBLE_MAYBE, at(1, None))],
)]
#[case::a_setting_through_a_macro(
    a_setting_through_a_macro(),
    vec![(SEVERAL, None), (ASYNC_IN_PARENTHESES, at(0, None))],
)]
#[case::beside_an_old_dispatch_attribute(
    quote!(#[singleton(bogus = 1)] #[dispatch(x)] #[transient]),
    vec![
        (SEVERAL, None),
        ("field 'd': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`", at(0, None)),
        ("field 'd' is marked #[dispatch(...)], which snapfit does not support; declare the dispatched type under #[container] with static_dispatch_for, such as #[static_dispatch_for(Store as Stores)], and give the field that type with its implementation, such as Arc<Stores>", None),
    ],
)]
#[case::beside_a_cfg_attr(
    quote!(#[cfg_attr(test, singleton)] #[singleton(fallible = maybe)] #[transient(fallible = maybe)]),
    vec![
        ("field 'd' cannot use #[cfg] or #[cfg_attr]; conditional dependencies are not supported", None),
        (SEVERAL, None),
        (FALLIBLE_MAYBE, at(0, None)),
        (FALLIBLE_MAYBE, at(1, None)),
    ],
)]
#[case::settings_read_after_the_attribute(
    quote!(#[singleton(build = constructor("f"))] #[transient(implementation = (a b))]),
    vec![
        (SEVERAL, None),
        ("constructor \"f\" on field 'd' must be written without quotes: build = constructor(f)", at(0, None)),
        ("field 'd': '(a b)' is not a type the container can build; write the type in full, such as implementation = StripeGateway", at(1, None)),
    ],
)]
fn several_lifecycles_are_refused_beside_every_problem_of_each(
    #[case] attributes: TokenStream,
    #[case] expected: Vec<(&str, Option<SettingPlace>)>,
) {
    let found = messages(attributes);
    let found: Vec<_> = found
        .iter()
        .map(|(words, place)| (words.as_str(), *place))
        .collect();
    assert_eq!(found, expected);
}
