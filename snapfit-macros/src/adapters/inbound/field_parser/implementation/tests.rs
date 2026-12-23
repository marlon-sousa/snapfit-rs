use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::tests::{messages_of, parsed_field};
use crate::domain::TypeShape;
use crate::test_support::through_a_macro;

mod blank_entry;
mod brackets;
mod lists;
mod one_list;
mod read_within;
mod untaken;

/// The field `reader` with `settings` in its `#[singleton(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[singleton(#settings)] reader: Arc<dyn Reader>)
}

fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&field(settings))
}

/// The factory-built field `db` with `settings` in its `#[singleton(...)]`.
fn factory_field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[singleton(build = factory, #settings)] db: Arc<Db>)
}

fn factory_messages(settings: TokenStream) -> Vec<String> {
    messages_of(&factory_field(settings))
}

fn implementation(settings: TokenStream) -> Option<syn::Type> {
    parsed_field(&field(settings))
        .unwrap()
        .syntax
        .implementation
}

#[rstest]
#[case::left_out(quote!(), None)]
#[case::alone(quote!(implementation = DiskReader), Some(parse_quote!(DiskReader)))]
#[case::with_a_type_of_several_parameters(
    quote!(implementation = Cache<Order, Clock>),
    Some(parse_quote!(Cache<Order, Clock>))
)]
#[case::between_other_settings(
    quote!(
        build = constructor(open),
        implementation = DiskReader,
        fallible = true
    ),
    Some(parse_quote!(DiskReader))
)]
fn implementation_is_read_as_the_type_written_beside_the_other_settings(
    #[case] settings: TokenStream,
    #[case] expected: Option<syn::Type>,
) {
    assert_eq!(implementation(settings), expected);
}

#[test]
fn implementation_written_through_a_macro_is_read_as_its_type() {
    let through_a_macro = through_a_macro(quote!(Cache<Order>));

    let read = implementation(quote!(implementation = #through_a_macro)).unwrap();

    assert_eq!(
        quote!(#read).to_string(),
        quote!(#through_a_macro).to_string()
    );
}

#[test]
fn a_field_naming_an_implementation_is_marked_named_and_keeps_its_arc_shape() {
    let dependency =
        parsed_field(&field(quote!(implementation = DiskReader, fallible = true))).unwrap();

    assert!(dependency.implementation.is_named());
    assert_eq!(dependency.shape, TypeShape::ArcTraitObject);
    assert!(dependency.is_fallible());
}

/// The refusal of `written` as no type the container can build.
fn not_a_type(written: &str) -> String {
    format!(
        "field 'reader': '{written}' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    )
}

fn needs_a_type() -> String {
    "field 'reader': implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway".to_owned()
}

#[rstest]
#[case::bare(quote!(implementation), needs_a_type())]
#[case::empty_parentheses(quote!(implementation()), needs_a_type())]
#[case::empty_string(quote!(implementation = ""), needs_a_type())]
#[case::in_parentheses(
    quote!(implementation(DiskReader)),
    "field 'reader': 'implementation(DiskReader)' writes its type in parentheses; write it after an equals sign: implementation = DiskReader".to_owned()
)]
#[case::quoted(
    quote!(implementation = "DiskReader"),
    "field 'reader': implementation takes a type, not a string; write it unquoted: implementation = DiskReader".to_owned()
)]
#[case::impl_trait(quote!(implementation = impl Reader), not_a_type("impl Reader"))]
#[case::impl_trait_inside(
    quote!(implementation = Cache<impl Reader>),
    not_a_type("Cache<impl Reader>")
)]
#[case::inferred(quote!(implementation = _), not_a_type("_"))]
#[case::inferred_inside(quote!(implementation = Cache<_>), not_a_type("Cache<_>"))]
#[case::inferred_beside_another_parameter(
    quote!(implementation = HashMap<_, String>),
    not_a_type("HashMap<_, String>")
)]
#[case::impl_trait_beside_another_parameter(
    quote!(implementation = Cache<impl Reader, u8>),
    not_a_type("Cache<impl Reader, u8>")
)]
#[case::a_trait_object(quote!(implementation = dyn Reader), not_a_type("dyn Reader"))]
#[case::an_expression(quote!(implementation = 3 + 4), not_a_type("3 + 4"))]
fn implementation_without_a_type_written_out_after_the_equals_sign_is_refused_at_the_field(
    #[case] settings: TokenStream,
    #[case] expected: String,
) {
    assert_eq!(messages(settings), [expected]);
}

#[test]
fn every_problem_of_implementation_is_reported_with_the_field_s_other_problems() {
    assert_eq!(
        messages(quote!(
            implementation = DiskReader,
            implementation = "DiskReader",
            fallible = "yes"
        )),
        [
            "field 'reader': fallible takes true or false, not \"yes\"; write fallible = true, or fallible = false",
            "field 'reader': implementation takes a type, not a string; write it unquoted: implementation = DiskReader",
            "field 'reader': implementation is given more than once; give the field one type to build",
        ]
    );
}

#[test]
fn a_bad_implementation_is_reported_beside_a_setting_the_attribute_does_not_have() {
    let reported = messages(quote!(implementation = impl Reader, unknown = 3));

    assert_eq!(reported.len(), 2, "{reported:?}");
    assert!(
        reported[0].contains("has no setting 'unknown'"),
        "{reported:?}"
    );
    assert_eq!(
        reported[1],
        "field 'reader': 'impl Reader' is not a type the container can build; write the type in full, such as implementation = StripeGateway"
    );
}

#[test]
fn a_misspelt_setting_is_offered_implementation() {
    let reported = messages(quote!(implementaton = DiskReader));

    assert!(
        reported[0].contains("did you mean implementation?"),
        "{reported:?}"
    );
}

#[test]
fn a_raw_implementation_keeps_its_spelling_and_has_the_key_of_the_plain_one() {
    let raw = parsed_field(&field(quote!(implementation = r#DiskReader))).unwrap();
    let plain = parsed_field(&field(quote!(implementation = DiskReader))).unwrap();

    let [raw] = raw.implementation.variants() else {
        panic!("one variant");
    };
    let [plain] = plain.implementation.variants() else {
        panic!("one variant");
    };
    assert_eq!(raw.name.as_str(), "r#DiskReader");
    assert_eq!(raw.key, plain.key);
}
