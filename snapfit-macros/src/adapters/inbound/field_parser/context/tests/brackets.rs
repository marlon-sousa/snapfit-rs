//! Tests: `context` with its type in brackets, that a macro passes or
//! that is read as the value after `=` would be.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::parse_field;
use super::{field, messages};
use crate::adapters::syntax::unwrapped;
use crate::test_support::through_a_macro;

#[test]
fn a_context_a_macro_passes_in_square_brackets_is_refused_as_written_by_hand() {
    let context = through_a_macro(quote!(&'static Config));
    assert_eq!(
        messages(quote!(context[#context])),
        [
            "field 'report': 'context[&'static Config]' writes its type in square brackets; write it after an equals sign: context = &'static Config"
        ]
    );
}

#[test]
fn types_a_macro_passes_in_braces_are_told_their_tuple() {
    let (disk, clock) = (
        through_a_macro(quote!(Disk)),
        through_a_macro(quote!(Clock)),
    );
    assert_eq!(
        messages(quote!(context{#disk, #clock})),
        [
            "field 'report': 'context{Disk, Clock}' writes its type in braces; write it after an equals sign: context = (Disk, Clock)"
        ]
    );
}

fn context_through_a_macro() -> TokenStream {
    let context = through_a_macro(quote!(&Request));
    quote!(context(#context))
}

#[rstest]
#[case::in_parentheses(quote!(context(&Request)), "'context(&Request)' writes its type in parentheses")]
#[case::before_a_trailing_comma(quote!(context{&Request,}), "'context{&Request,}' writes its type in braces")]
#[case::through_a_macro(
    context_through_a_macro(),
    "'context(&Request)' writes its type in parentheses"
)]
fn a_context_in_brackets_is_kept_beside_their_refusal(
    #[case] settings: TokenStream,
    #[case] refused: &str,
) {
    let (declaration, refusals) = parse_field(&field(settings)).unwrap().into_parts();
    let context: syn::Type = parse_quote!(&Request);
    assert_eq!(
        declaration.syntax.context.as_ref().map(unwrapped),
        Some(&context)
    );
    let refusals: Vec<String> = refusals.iter().map(ToString::to_string).collect();
    assert_eq!(
        refusals,
        [format!(
            "field 'report': {refused}; write it after an equals sign: context = &Request"
        )]
    );
}

#[rstest]
#[case::no_type(
    quote!(context(impl Fn())),
    "'context(impl Fn())' writes its type in parentheses; write its type after an equals sign, such as context = &ReportRequest",
    Some("'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest")
)]
#[case::a_quoted_blank(
    quote!(context[""]),
    "'context[\"\"]' writes its type in square brackets; write its type after an equals sign, such as context = &ReportRequest",
    Some("context needs a type; write the type the field's getter takes, such as context = &ReportRequest")
)]
#[case::several_types(
    quote!(context(Config, Clock)),
    "'context(Config, Clock)' writes its type in parentheses; write it after an equals sign: context = (Config, Clock)",
    None
)]
#[case::an_array_s_contents(
    quote!(context[u8; 4]),
    "'context[u8; 4]' writes its type in square brackets; write it after an equals sign: context = [u8; 4]",
    None
)]
#[case::an_array_s_contents_holding_no_type(
    quote!(context(impl Fn(); 4)),
    "'context(impl Fn(); 4)' writes its type in parentheses; write its type after an equals sign, such as context = &ReportRequest",
    None
)]
fn a_context_in_brackets_is_refused_as_after_an_equals_sign_when_it_reads_as_one(
    #[case] settings: TokenStream,
    #[case] brackets: &str,
    #[case] read: Option<&str>,
) {
    let expected: Vec<String> = std::iter::once(brackets)
        .chain(read)
        .map(about_the_field)
        .collect();
    assert_eq!(messages(settings), expected);
}

fn about_the_field(message: &str) -> String {
    format!("field 'report': {message}")
}
