//! Tests: `error` with its type in brackets, read as the value after `=`
//! would be.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::parse_field;
use super::{field, messages};

#[test]
fn an_error_in_brackets_is_kept_beside_their_refusal() {
    let settings = quote!(fallible = true, error[io::Error]);
    let (declaration, refusals) = parse_field(&field(settings)).unwrap().into_parts();
    let error: syn::Type = parse_quote!(io::Error);
    assert_eq!(declaration.syntax.error.as_ref(), Some(&error));
    let refusals: Vec<String> = refusals.iter().map(ToString::to_string).collect();
    assert_eq!(
        refusals,
        [
            "field 'session': 'error[io::Error]' writes its type in square brackets; write it after an equals sign: error = io::Error"
        ]
    );
}

#[rstest]
#[case::quoted(
    quote!(fallible = true, error("io")),
    "'error(\"io\")' writes its type in parentheses; write its type after an equals sign, such as error = OpenFailed",
    Some("error takes a type, not a string; write it unquoted: error = io")
)]
#[case::an_array_s_contents_holding_no_type(
    quote!(fallible = true, error(Foo Bar; 4)),
    "'error(Foo Bar; 4)' writes its type in parentheses; write its type after an equals sign, such as error = OpenFailed",
    None
)]
fn an_error_in_brackets_is_refused_as_after_an_equals_sign_when_it_reads_as_one(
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
    format!("field 'session': {message}")
}
