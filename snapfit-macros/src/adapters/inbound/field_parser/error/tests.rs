use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use super::super::parse_field;
use crate::domain::VariantNaming;
use crate::test_support::through_a_macro;

/// The field `session` with `settings` in its `#[transient(...)]`.
fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[transient(#settings)] session: Session)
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
fn error_is_read_as_the_type_written_beside_the_other_settings() {
    let failed: syn::Type = parse_quote!(io::Error);
    let cases = [
        quote!(fallible = true, error = io::Error),
        quote!(
            deps = [vault],
            error = io::Error,
            fallible = true,
            build = factory
        ),
        quote!(error = io::Error, context = &Choice, fallible = true),
    ];
    for settings in cases {
        let declaration = parse_field(&field(settings.clone())).unwrap();
        assert_eq!(
            declaration.syntax.error.as_ref(),
            Some(&failed),
            "{settings}"
        );
        assert_eq!(declaration.error.as_ref(), Some(&failed), "{settings}");
    }
}

#[test]
fn a_field_without_error_has_none() {
    let declaration = parse_field(&field(quote!(fallible = true))).unwrap();
    assert_eq!(declaration.syntax.error, None);
    assert_eq!(declaration.error, None);
}

#[test]
fn an_error_passed_through_a_macro_is_kept_as_written() {
    let grouped = through_a_macro(quote!(OpenFailed));
    let declaration = parse_field(&field(quote!(fallible = true, error = #grouped))).unwrap();
    assert!(matches!(
        declaration.syntax.error,
        Some(syn::Type::Group(_))
    ));
}

#[test]
fn an_error_written_in_another_shape_is_refused_at_the_field() {
    let bare = "field 'session': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed";
    let not_a_type = |written: &str| {
        format!(
            "field 'session': '{written}' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed"
        )
    };
    let cases = [
        (quote!(error), bare.to_string()),
        (quote!(error()), bare.to_string()),
        (quote!(error = ""), bare.to_string()),
        (
            quote!(error(OpenFailed)),
            "field 'session': 'error(OpenFailed)' writes its type in parentheses; write it after an equals sign: error = OpenFailed".to_string(),
        ),
        (
            quote!(error = "OpenFailed"),
            "field 'session': error takes a type, not a string; write it unquoted: error = OpenFailed".to_string(),
        ),
        (quote!(error = impl Error), not_a_type("impl Error")),
        (quote!(error = _), not_a_type("_")),
        (quote!(error = Self), not_a_type("Self")),
        (quote!(error = Box<Self>), not_a_type("Box<Self>")),
        (quote!(error = 3), not_a_type("3")),
    ];
    for (settings, expected) in cases {
        assert_eq!(
            messages(quote!(fallible = true, #settings)),
            [expected],
            "{settings}"
        );
    }
}

#[test]
fn self_passed_through_a_macro_is_refused_as_written_by_hand() {
    let grouped = through_a_macro(quote!(Self));
    assert_eq!(messages(quote!(fallible = true, error = #grouped)).len(), 1);
}

#[test]
fn a_second_error_is_refused_once() {
    assert_eq!(
        messages(quote!(fallible = true, error = A, error = B)),
        ["field 'session': error is given more than once; give the field one error type"]
    );
}

#[test]
fn every_problem_of_the_errors_is_reported_with_the_fields_other_problems() {
    assert_eq!(
        messages(quote!(error, error = 3, context, fallible)),
        [
            "field 'session': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'session': context needs a type; write the type the field's getter takes, such as context = &ReportRequest",
            "field 'session': error needs a type; write the type of the error that building the field returns, such as error = OpenFailed",
            "field 'session': '3' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed",
            "field 'session': error is given more than once; give the field one error type",
        ]
    );
}

#[test]
fn an_error_is_still_refused_beside_a_setting_darling_cannot_read() {
    let found = messages(quote!(bogus, error));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].contains("Unknown field: `bogus`"), "{found:?}");
    assert!(found[0].contains("`error`"), "{found:?}");
    assert!(found[1].contains("error needs a type"), "{found:?}");
}

#[test]
fn a_field_s_name_in_pascal_case_names_a_variant_unless_it_is_no_identifier_or_a_keyword() {
    let cases = [
        (quote!(session), VariantNaming::Identifier),
        (quote!(open_session), VariantNaming::Identifier),
        (quote!(r#type), VariantNaming::Identifier),
        (quote!(_1), VariantNaming::NotAnIdentifier),
        (quote!(self_), VariantNaming::NotAnIdentifier),
    ];
    for (name, naming) in cases {
        let declared: syn::Field = parse_quote!(#[transient] #name: Session);
        assert_eq!(
            parse_field(&declared).unwrap().variant_naming,
            naming,
            "{name}"
        );
    }
}
