use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::tests::{messages_of, parsed_field};
use crate::domain::Borrowing;
use crate::test_support::through_a_macro;

mod brackets;
mod type_macro;

/// The field `report` with `settings` in its `#[transient(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[transient(#settings)] report: Report)
}

/// Every problem the field reports, as the user reads it.
fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&field(settings))
}

#[rstest]
#[case::alone(quote!(context = &ReportRequest))]
#[case::among_others(quote!(deps = [config], context = &ReportRequest, build = factory))]
#[case::before_another(quote!(context = &ReportRequest, implementation = Daily))]
fn context_is_read_as_the_type_written_beside_the_other_settings(#[case] settings: TokenStream) {
    let request: syn::Type = parse_quote!(&ReportRequest);
    let declaration = parsed_field(&field(settings)).unwrap();
    assert_eq!(declaration.syntax.context.as_ref(), Some(&request));
    let context = declaration.context.unwrap();
    assert_eq!(context.borrowing, Borrowing::Shared);
    assert_eq!(context.shown.as_str(), "&ReportRequest");
}

#[test]
fn a_field_without_context_has_none() {
    let declaration = parsed_field(&field(quote!(deps = [config]))).unwrap();
    assert_eq!(declaration.syntax.context, None);
    assert_eq!(declaration.context, None);
}

#[test]
fn a_context_passed_through_a_macro_is_kept_as_written_and_compared_as_by_hand() {
    let grouped = through_a_macro(quote!(&ReportRequest));
    let by_macro = parsed_field(&field(quote!(context = #grouped))).unwrap();
    let by_hand = parsed_field(&field(quote!(context = &ReportRequest))).unwrap();
    assert_eq!(
        by_macro.context.map(|context| context.compared),
        by_hand.context.map(|context| context.compared)
    );
    assert!(matches!(by_macro.syntax.context, Some(syn::Type::Group(_))));
}

#[rstest]
#[case::bare(
    quote!(context),
    "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest"
)]
#[case::empty_parentheses(
    quote!(context()),
    "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest"
)]
#[case::empty_string(
    quote!(context = ""),
    "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest"
)]
#[case::in_parentheses(
    quote!(context(&ReportRequest)),
    "field 'report': 'context(&ReportRequest)' writes its type in parentheses; write it after an equals sign: context = &ReportRequest"
)]
#[case::in_square_brackets(
    quote!(context[&ReportRequest]),
    "field 'report': 'context[&ReportRequest]' writes its type in square brackets; write it after an equals sign: context = &ReportRequest"
)]
#[case::array_type_in_square_brackets(
    quote!(context[u8; 4]),
    "field 'report': 'context[u8; 4]' writes its type in square brackets; write it after an equals sign: context = [u8; 4]"
)]
#[case::array_type_in_braces(
    quote!(context{u8; 4}),
    "field 'report': 'context{u8; 4}' writes its type in braces; write it after an equals sign: context = [u8; 4]"
)]
#[case::array_type_in_parentheses(
    quote!(context(u8; 4)),
    "field 'report': 'context(u8; 4)' writes its type in parentheses; write it after an equals sign: context = [u8; 4]"
)]
#[case::an_array_held_in_parentheses(quote!(context([u8; 4])),
    "field 'report': 'context([u8; 4])' writes its type in parentheses; write it after an equals sign: context = [u8; 4]"
)]
#[case::one_type_before_a_trailing_comma(
    quote!(context[&Config,]),
    "field 'report': 'context[&Config,]' writes its type in square brackets; write it after an equals sign: context = &Config"
)]
#[case::two_types_in_braces(
    quote!(context{Config, Clock}),
    "field 'report': 'context{Config, Clock}' writes its type in braces; write it after an equals sign: context = (Config, Clock)"
)]
#[case::two_types_in_parentheses(
    quote!(context(Config, Clock)),
    "field 'report': 'context(Config, Clock)' writes its type in parentheses; write it after an equals sign: context = (Config, Clock)"
)]
#[case::slice_type_in_square_brackets(
    quote!(context[&[u8]]),
    "field 'report': 'context[&[u8]]' writes its type in square brackets; write it after an equals sign: context = &[u8]"
)]
#[case::in_braces(
    quote!(context{&ReportRequest}),
    "field 'report': 'context{&ReportRequest}' writes its type in braces; write it after an equals sign: context = &ReportRequest"
)]
#[case::empty_braces(
    quote!(context{}),
    "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest"
)]
#[case::in_square_brackets_through_a_macro(
    {
        let grouped = through_a_macro(quote!([&ReportRequest]));
        quote!(context #grouped)
    },
    "field 'report': 'context[&ReportRequest]' writes its type in square brackets; write it after an equals sign: context = &ReportRequest"
)]
#[case::quoted(
    quote!(context = "&ReportRequest"),
    "field 'report': context takes a type, not a string; write it unquoted: context = &ReportRequest"
)]
#[case::impl_trait(
    quote!(context = impl Read),
    "field 'report': 'impl Read' is not a type the container can name; write the type in full, such as context = &ReportRequest"
)]
#[case::inferred_argument(
    quote!(context = Vec<_>),
    "field 'report': 'Vec<_>' is not a type the container can name; write the type in full, such as context = &ReportRequest"
)]
#[case::number(
    quote!(context = 3),
    "field 'report': '3' is not a type the container can name; write the type in full, such as context = &ReportRequest"
)]
fn a_context_written_in_another_shape_is_refused_at_the_field(
    #[case] settings: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(settings), [expected]);
}

#[rstest]
#[case::boxed_fn_trait(quote!(context = Box<dyn Fn(&str) -> String>))]
#[case::trait_object(quote!(context = &dyn Lookup))]
#[case::placeholder_lifetime(quote!(context = Request<'_>))]
#[case::exclusive_self(quote!(context = &mut Self))]
fn every_type_generated_code_can_name_is_read_for_a_policy_to_check(#[case] settings: TokenStream) {
    let declaration = parsed_field(&field(settings)).unwrap();
    assert!(declaration.context.is_some());
}

#[test]
fn a_second_context_is_refused_once() {
    assert_eq!(
        messages(quote!(context = &A, context = &B)),
        ["field 'report': context is given more than once; give the field one context"]
    );
}

#[test]
fn every_problem_of_the_contexts_is_reported_with_the_fields_other_problems() {
    assert_eq!(
        messages(quote!(context, context = 3, implementation, fallible)),
        [
            "field 'report': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'report': implementation needs a type; write the type the container builds for the field, such as implementation = StripeGateway",
            "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
            "field 'report': '3' is not a type the container can name; write the type in full, such as context = &ReportRequest",
            "field 'report': context is given more than once; give the field one context",
        ]
    );
}

#[test]
fn a_context_is_still_refused_beside_a_setting_the_attribute_does_not_have() {
    let found = messages(quote!(bogus, context));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("has no setting 'bogus'"), "{found:?}");
    assert!(found[0].ends_with("context and error"), "{found:?}");
    assert!(found[1].contains("context needs a type"), "{found:?}");
}

#[test]
fn context_repeated_in_other_brackets_is_refused_for_each_copy_and_as_written_again() {
    assert_eq!(
        messages(quote!(context[&ReportRequest], context{&ReportRequest})),
        [
            "field 'report': 'context[&ReportRequest]' writes its type in square brackets; write it after an equals sign: context = &ReportRequest",
            "field 'report': 'context{&ReportRequest}' writes its type in braces; write it after an equals sign: context = &ReportRequest",
            "field 'report': context is given more than once; give the field one context",
        ]
    );
}
