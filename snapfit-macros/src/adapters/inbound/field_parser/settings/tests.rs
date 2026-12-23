use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::tests::messages_of;
use crate::test_support::through_a_macro;

/// The messages of the field `cache` with `settings` in its `#[singleton(...)]`.
fn messages(settings: proc_macro2::TokenStream) -> Vec<String> {
    let field: syn::Field = syn::parse_quote!(#[singleton(#settings)] cache: Cache);
    messages_of(&field)
}

const UNKNOWN_OTHER: &str = "field 'cache': #[singleton] has no setting 'other'; its settings are deps, build, implementation, implementations, async and fallible";

const UNKNOWN_BOGUS: &str = "field 'cache': #[singleton] has no setting 'bogus'; its settings are deps, build, implementation, implementations, async and fallible";

fn unknown_build(word: &str) -> String {
    format!(
        "build = {word} on field 'cache' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor({word}) to call a function of that name"
    )
}

#[rstest]
#[case::build(quote!(build = frobnicate, bogus), unknown_build("frobnicate"))]
#[case::fallible(
    quote!(bogus, fallible = maybe),
    "field 'cache': fallible takes true or false, not maybe; write fallible = true, or fallible = false".to_string()
)]
#[case::build_through_a_macro(
    {
        let word = through_a_macro(quote!(frobnicate));
        quote!(bogus, build = #word)
    },
    unknown_build("frobnicate")
)]
fn a_bad_setting_is_reported_beside_a_setting_that_does_not_read(
    #[case] settings: TokenStream,
    #[case] expected: String,
) {
    assert_eq!(messages(settings), [UNKNOWN_BOGUS.to_string(), expected]);
}

#[test]
fn every_bad_setting_is_reported_beside_several_that_do_not_read() {
    assert_eq!(
        messages(quote!(
            build = "default",
            fallible,
            deps = [a + 1],
            bogus,
            other
        )),
        [
            UNKNOWN_BOGUS,
            UNKNOWN_OTHER,
            "build \"default\" on field 'cache' must be written without quotes: build = default",
            "field 'cache': fallible needs a value; write fallible = true to have the container return the field's error, or leave fallible out",
            "field 'cache': the deps entry 'a + 1' is not the name of a field; write another field's name, such as config",
        ]
    );
}

#[test]
fn each_bad_build_of_a_repeated_build_is_reported_beside_the_repetition() {
    assert_eq!(
        messages(quote!(build = frobnicate, build = sideways)),
        [
            unknown_build("frobnicate"),
            "field 'cache': the setting 'build' is written more than once; keep one".to_string(),
            unknown_build("sideways"),
        ]
    );
}

#[test]
fn good_settings_add_nothing_to_a_setting_that_does_not_read() {
    assert_eq!(
        messages(quote!(
            build = default,
            fallible = true,
            deps = [config],
            bogus
        )),
        [UNKNOWN_BOGUS]
    );
}

#[test]
fn every_bad_implementation_is_reported_after_the_other_bad_settings() {
    assert_eq!(
        messages(quote!(
            implementation = impl Reader,
            build = frobnicate,
            bogus,
            implementation = Disk
        )),
        [
            UNKNOWN_BOGUS.to_string(),
            unknown_build("frobnicate"),
            "field 'cache': 'impl Reader' is not a type the container can build; write the type in full, such as implementation = StripeGateway".to_string(),
            "field 'cache': implementation is given more than once; give the field one type to build".to_string(),
        ]
    );
}

#[test]
fn every_unknown_setting_is_reported_beside_a_repeated_implementation() {
    assert_eq!(
        messages(quote!(
            bogus,
            implementation = Disk,
            other(a, b),
            implementation = Disk,
            fallible = 3
        )),
        [
            UNKNOWN_BOGUS,
            UNKNOWN_OTHER,
            "field 'cache': fallible takes true or false, not 3; write fallible = true, or fallible = false",
            "field 'cache': implementation is given more than once; give the field one type to build",
        ]
    );
}

#[rstest]
#[case::through_a_macro({
    let bogus = through_a_macro(quote!(bogus));
    let other = through_a_macro(quote!(other = 3));
    quote!(#bogus, #other)
})]
#[case::raw(quote!(r#bogus, r#other = 3))]
fn every_unknown_setting_is_reported_on_its_own_by_its_plain_name(#[case] settings: TokenStream) {
    assert_eq!(messages(settings), [UNKNOWN_BOGUS, UNKNOWN_OTHER]);
}

#[test]
fn an_unknown_setting_written_raw_and_plain_is_refused_each_time() {
    assert_eq!(
        messages(quote!(r#bogus, bogus, r#other = 3)),
        [UNKNOWN_BOGUS, UNKNOWN_OTHER, UNKNOWN_BOGUS]
    );
}
