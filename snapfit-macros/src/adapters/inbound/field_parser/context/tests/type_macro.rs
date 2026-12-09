//! Unit tests: a type macro anywhere in a context is refused at its field.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::messages;
use crate::test_support::through_a_macro;

#[rstest]
#[case::alone(quote!(context = request_type!()), "request_type!()", "request_type!")]
#[case::behind_a_reference(quote!(context = &request_type!()), "&request_type!()", "request_type!")]
#[case::path_in_an_argument(
    quote!(context = &Vec<types::request!()>),
    "&Vec<types::request!()>",
    "types::request!"
)]
#[case::in_a_tuple_array(
    quote!(context = (Query, [request_type!(); 2])),
    "(Query, [request_type!() ; 2])",
    "request_type!"
)]
#[case::first_of_two(
    quote!(context = Box<dyn Fn(first!()) -> second!()>),
    "Box<dyn Fn(first!()) -> second!()>",
    "first!"
)]
#[case::qualified_self(
    quote!(context = <request_type!() as Tr>::X),
    "<request_type!() as Tr>::X",
    "request_type!"
)]
#[case::brackets(
    quote!(context = &dyn Gen<request_type![]>),
    "&dyn Gen<request_type![]>",
    "request_type!"
)]
#[case::braces(
    quote!(context = Box<dyn Fn(request_type!{}) -> !>),
    "Box<dyn Fn(request_type!{}) -> !>",
    "request_type!"
)]
fn a_type_macro_anywhere_in_a_context_is_refused_at_the_field_naming_it(
    #[case] settings: TokenStream,
    #[case] context: &str,
    #[case] type_macro: &str,
) {
    assert_eq!(
        messages(settings),
        [format!(
            "field 'report': '{context}' is written with the type macro '{type_macro}', and snapfit cannot check the references, lifetimes or Self it writes; write the type itself, such as context = &ReportRequest"
        )]
    );
}

#[test]
fn a_type_macro_inside_a_type_a_macro_rules_passes_is_refused_too() {
    let grouped = through_a_macro(quote!(&request_type!()));
    let found = messages(quote!(context = #grouped));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("the type macro 'request_type!'"),
        "{found:?}"
    );
}

#[test]
fn a_type_macro_is_reported_with_the_fields_other_problems() {
    assert_eq!(
        messages(quote!(context = request_type!(), context = &m!(), fallible)),
        [
            "field 'report': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'report': 'request_type!()' is written with the type macro 'request_type!', and snapfit cannot check the references, lifetimes or Self it writes; write the type itself, such as context = &ReportRequest",
            "field 'report': '&m!()' is written with the type macro 'm!', and snapfit cannot check the references, lifetimes or Self it writes; write the type itself, such as context = &ReportRequest",
            "field 'report': context is given more than once; give the field one context",
        ]
    );
}
