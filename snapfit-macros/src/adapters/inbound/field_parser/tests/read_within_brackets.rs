//! Tests: a setting that takes types, written with brackets right after
//! its word, is read as it would be after `=`, so that the field keeps its
//! types beside the refusal of the brackets and each type the setting
//! refuses is refused in the setting's own words.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::parse_field;
use super::messages_of;
use crate::adapters::syntax::{FieldDeclaration, unwrapped};
use crate::domain::Implementation;
use crate::test_support::through_a_macro;

/// The field `report` with `settings` in its `#[transient(...)]`, read,
/// with the message of each refusal that leaves it usable.
fn read(settings: TokenStream) -> (FieldDeclaration, Vec<String>) {
    let field: syn::Field = parse_quote!(#[transient(#settings)] report: Report);
    let (declaration, refused) = parse_field(&field).unwrap().into_parts();
    let refused = refused.iter().map(ToString::to_string).collect();
    (declaration, refused)
}

fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&parse_quote!(#[transient(#settings)] report: Report))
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
    let (declaration, refusals) = read(settings);
    let context: syn::Type = parse_quote!(&Request);
    assert_eq!(
        declaration.syntax.context.as_ref().map(unwrapped),
        Some(&context)
    );
    assert_eq!(
        refusals,
        [format!(
            "field 'report': {refused}; write it after an equals sign: context = &Request"
        )]
    );
}

#[test]
fn an_error_in_brackets_is_kept_beside_their_refusal() {
    let (declaration, refusals) = read(quote!(fallible = true, error[io::Error]));
    let error: syn::Type = parse_quote!(io::Error);
    assert_eq!(declaration.syntax.error.as_ref(), Some(&error));
    assert_eq!(
        refusals,
        [
            "field 'report': 'error[io::Error]' writes its type in square brackets; write it after an equals sign: error = io::Error"
        ]
    );
}

#[test]
fn implementations_in_brackets_are_kept_beside_their_refusal() {
    let field: syn::Field = parse_quote!(
        #[singleton(build = factory, implementations{Disk, Memory})]
        store: Arc<dyn Store>
    );
    let (declaration, refusals) = parse_field(&field).unwrap().into_parts();
    let refusals: Vec<_> = refusals.iter().map(ToString::to_string).collect();
    assert!(
        matches!(&declaration.implementation, Implementation::Listed(types) if types.len() == 2)
    );
    assert_eq!(
        refusals,
        [
            "field 'store': 'implementations{Disk, Memory}' writes its types in braces; write them in square brackets: implementations = [Disk, Memory]"
        ]
    );
}

#[rstest]
#[case::a_context_that_is_no_type(
    quote!(context(impl Fn())),
    &[
        "'context(impl Fn())' writes its type in parentheses; write its type after an equals sign, such as context = &ReportRequest",
        "'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest",
    ]
)]
#[case::a_quoted_error(
    quote!(fallible = true, error("io")),
    &[
        "'error(\"io\")' writes its type in parentheses; write its type after an equals sign, such as error = OpenFailed",
        "error takes a type, not a string; write it unquoted: error = io",
    ]
)]
#[case::a_quoted_blank_context(
    quote!(context[""]),
    &[
        "'context[\"\"]' writes its type in square brackets; write its type after an equals sign, such as context = &ReportRequest",
        "context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
    ]
)]
#[case::several_settings_at_once(
    quote!(context{impl Fn()}, fallible = true, error["io"]),
    &[
        "'context{impl Fn()}' writes its type in braces; write its type after an equals sign, such as context = &ReportRequest",
        "'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest",
        "'error[\"io\"]' writes its type in square brackets; write its type after an equals sign, such as error = OpenFailed",
        "error takes a type, not a string; write it unquoted: error = io",
    ]
)]
fn a_type_in_brackets_the_setting_refuses_is_refused_after_the_brackets(
    #[case] settings: TokenStream,
    #[case] expected: &[&str],
) {
    let expected: Vec<String> = expected
        .iter()
        .map(|message| format!("field 'report': {message}"))
        .collect();
    assert_eq!(messages(settings), expected);
}

#[rstest]
#[case::several_types(quote!(context(Config, Clock)))]
#[case::an_array_s_contents(quote!(context[u8; 4]))]
fn brackets_holding_no_one_value_are_only_refused(#[case] settings: TokenStream) {
    assert_eq!(messages(settings).len(), 1);
}
