use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use super::super::parse_field;
use crate::domain::Borrowing;
use crate::test_support::through_a_macro;

/// The field `report` with `settings` in its `#[transient(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[transient(#settings)] report: Report)
}

/// Every problem the field reports, as the user reads it.
fn messages(settings: TokenStream) -> Vec<String> {
    parse_field(&field(settings))
        .unwrap_err()
        .into_iter()
        .map(|error| error.to_string())
        .collect()
}

#[test]
fn context_is_read_as_the_type_written_beside_the_other_settings() {
    let request: syn::Type = parse_quote!(&ReportRequest);
    let cases = [
        quote!(context = &ReportRequest),
        quote!(deps = [config], context = &ReportRequest, build = factory),
        quote!(context = &ReportRequest, implementation = Daily),
    ];
    for settings in cases {
        let declaration = parse_field(&field(settings.clone())).unwrap();
        assert_eq!(
            declaration.syntax.context.as_ref(),
            Some(&request),
            "{settings}"
        );
        let context = declaration.context.unwrap();
        assert_eq!(context.borrowing, Borrowing::Shared, "{settings}");
        assert_eq!(context.shown.as_str(), "&ReportRequest", "{settings}");
    }
}

#[test]
fn a_field_without_context_has_none() {
    let declaration = parse_field(&field(quote!(deps = [config]))).unwrap();
    assert_eq!(declaration.syntax.context, None);
    assert_eq!(declaration.context, None);
}

#[test]
fn a_context_passed_through_a_macro_is_kept_as_written_and_compared_as_by_hand() {
    let grouped = through_a_macro(quote!(&ReportRequest));
    let by_macro = parse_field(&field(quote!(context = #grouped))).unwrap();
    let by_hand = parse_field(&field(quote!(context = &ReportRequest))).unwrap();
    assert_eq!(
        by_macro.context.map(|context| context.compared),
        by_hand.context.map(|context| context.compared)
    );
    assert!(matches!(by_macro.syntax.context, Some(syn::Type::Group(_))));
}

#[test]
fn a_context_written_in_another_shape_is_refused_at_the_field() {
    let cases = [
        (
            quote!(context),
            "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
        ),
        (
            quote!(context()),
            "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
        ),
        (
            quote!(context = ""),
            "field 'report': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
        ),
        (
            quote!(context(&ReportRequest)),
            "field 'report': 'context(&ReportRequest)' writes its type in parentheses; write it after an equals sign: context = &ReportRequest",
        ),
        (
            quote!(context = "&ReportRequest"),
            "field 'report': context takes a type, not a string; write it unquoted: context = &ReportRequest",
        ),
        (
            quote!(context = impl Read),
            "field 'report': 'impl Read' is not a type the container can name; write the type in full, such as context = &ReportRequest",
        ),
        (
            quote!(context = Vec<_>),
            "field 'report': 'Vec<_>' is not a type the container can name; write the type in full, such as context = &ReportRequest",
        ),
        (
            quote!(context = 3),
            "field 'report': '3' is not a type the container can name; write the type in full, such as context = &ReportRequest",
        ),
    ];
    for (settings, expected) in cases {
        assert_eq!(messages(settings.clone()), [expected], "{settings}");
    }
}

#[test]
fn every_type_generated_code_can_name_is_read_for_a_policy_to_check() {
    let cases = [
        quote!(context = Box<dyn Fn(&str) -> String>),
        quote!(context = &dyn Lookup),
        quote!(context = Request<'_>),
        quote!(context = &mut Self),
    ];
    for settings in cases {
        let declaration = parse_field(&field(settings.clone())).unwrap();
        assert!(declaration.context.is_some(), "{settings}");
    }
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
fn a_context_is_still_refused_beside_a_setting_darling_cannot_read() {
    let found = messages(quote!(bogus, context));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("Unknown field: `bogus`"), "{found:?}");
    assert!(found[0].contains("`context`"), "{found:?}");
    assert!(found[1].contains("context needs a type"), "{found:?}");
}

#[test]
fn a_type_macro_anywhere_in_a_context_is_refused_at_the_field_naming_it() {
    let message = |context: &str, type_macro: &str| {
        format!(
            "field 'report': '{context}' is written with the type macro {type_macro}, whose references, lifetimes and Self snapfit cannot check; write the type itself, such as context = &ReportRequest"
        )
    };
    let cases = [
        (
            quote!(context = request_type!()),
            message("request_type!()", "request_type!"),
        ),
        (
            quote!(context = &request_type!()),
            message("&request_type!()", "request_type!"),
        ),
        (
            quote!(context = &Vec<types::request!()>),
            message("&Vec<types::request!()>", "types::request!"),
        ),
        (
            quote!(context = (Query, [request_type!(); 2])),
            message("(Query, [request_type!() ; 2])", "request_type!"),
        ),
        (
            quote!(context = Box<dyn Fn(first!()) -> second!()>),
            message("Box<dyn Fn(first!()) -> second!()>", "first!"),
        ),
    ];
    for (settings, expected) in cases {
        assert_eq!(messages(settings.clone()), [expected], "{settings}");
    }
}

#[test]
fn a_type_macro_inside_a_type_a_macro_rules_passes_is_refused_too() {
    let grouped = through_a_macro(quote!(&request_type!()));
    let found = messages(quote!(context = #grouped));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("the type macro request_type!"),
        "{found:?}"
    );
}
