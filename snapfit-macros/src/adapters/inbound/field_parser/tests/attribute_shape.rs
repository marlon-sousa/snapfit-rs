//! Tests: a field attribute whose settings are not in parentheses.

use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::{message, parsed_field};
use crate::domain::{SettingPlace, SettingPosition};
use crate::test_support::{message_and_place, through_a_macro};

#[rstest]
#[case::singleton_in_square_brackets(
    parse_quote!(#[singleton[build = default]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]"
)]
#[case::transient_in_braces(
    parse_quote!(#[transient{build = default}] db: Database),
    "field 'db': snapfit's attributes take their settings in parentheses, not in braces; write #[transient(build = default)]"
)]
#[case::empty_square_brackets(
    parse_quote!(#[singleton[]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton]"
)]
#[case::empty_braces(
    parse_quote!(#[singleton{}] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in braces; write #[singleton]"
)]
#[case::raw_word(
    parse_quote!(#[r#singleton[build = default]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = default)]"
)]
#[case::several_settings(
    parse_quote!(#[singleton[build = builder(start = new, finish = done), deps = [a], async = true]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = builder(start = new, finish = done), deps = [a], async = true)]"
)]
#[case::empty_entries(
    parse_quote!(#[singleton[fallible = true,, deps = [config,, disk]]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(fallible = true, deps = [config, disk])]"
)]
#[case::only_empty_entries(
    parse_quote!(#[transient{,,}] db: Database),
    "field 'db': snapfit's attributes take their settings in parentheses, not in braces; write #[transient]"
)]
#[case::a_path_and_a_parent_entry(
    parse_quote!(#[singleton[build = constructor(Self::open), deps = [parent(db)]]] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(build = constructor(Self::open), deps = [parent(db)])]"
)]
#[case::a_value_through_a_macro(
    {
        let value = through_a_macro(quote!(true));
        parse_quote!(#[singleton[fallible = #value]] db: Arc<Database>)
    },
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[singleton(fallible = true)]"
)]
#[case::a_type_through_a_macro(
    {
        let context = through_a_macro(quote!(&'static Config));
        parse_quote!(#[transient[context = #context]] db: Database)
    },
    "field 'db': snapfit's attributes take their settings in parentheses, not in square brackets; write #[transient(context = &'static Config)]"
)]
#[case::after_an_equals_sign(
    parse_quote!(#[singleton = "default"] db: Arc<Database>),
    "field 'db': snapfit's attributes take their settings in parentheses, not after '='"
)]
fn an_attribute_with_its_settings_outside_parentheses_is_refused_naming_what_was_written(
    #[case] field: syn::Field,
    #[case] expected: &str,
) {
    assert_eq!(message(&field), expected);
}

#[test]
fn settings_in_other_brackets_point_at_themselves_when_another_setting_does_not_read() {
    let field: syn::Field = parse_quote!(#[singleton(fallible{true}, bogus = 1, deps[], async{true})] db: Arc<Database>);

    let refusals: Vec<_> = parsed_field(&field)
        .unwrap_err()
        .iter()
        .map(message_and_place)
        .collect();

    let at = |index| Some(SettingPlace::Field(SettingPosition::new(index)));
    assert_eq!(
        refusals,
        [
            (
                "field 'db': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`".to_owned(),
                None
            ),
            (
                "field 'db': fallible takes its value after '=', not in braces; write fallible = true, or fallible = false".to_owned(),
                at(0)
            ),
            (
                "field 'db': 'deps[]' leaves out the equals sign before its square brackets; write deps = []".to_owned(),
                at(2)
            ),
            (
                "field 'db': async takes its value after '=', not in braces; write async = true, or async = false".to_owned(),
                at(3)
            ),
        ]
    );
}
