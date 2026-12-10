//! Tests: a setting written again is refused beside several other
//! mistakes at once, and when written through a macro.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::{compile_errors, container_attribute};
use crate::test_support::through_a_macro;

const UNKNOWN: &str = "unknown dependency 'confog' on field 'db'. You must choose between the dependencies the container can wire: [config]";
const BOGUS: &str = "Unknown field: `bogus`. Available values: `concurrent_build`, `crate`, `field_defaults`, `introspection`, `parent`";
const CRATE_AGAIN: &str = "the setting 'crate' is written more than once; keep one";
const BUILD_AGAIN: &str = "field 'config': the setting 'build' is written more than once; keep one";
const SECOND: &str = "multiple #[container] attributes are not allowed";
const BOTH: &str = "field 'config': implementation and implementations are both given; keep implementation for the one type the container builds, or implementations, beside build = factory, for the types its factory may return";

/// The errors of a container written with `args`, a field `config`
/// written as `field`, and a field `db` that names an unknown dependency.
fn errors(args: TokenStream, field: TokenStream) -> Vec<String> {
    compile_errors(&container_attribute(
        args,
        quote! {
            pub struct App {
                #field
                config: Arc<Config>,
                #[singleton(deps = [confog])]
                db: Arc<Database>,
            }
        },
    ))
}

fn a_copy_through_a_macro(first: TokenStream) -> TokenStream {
    let copy = through_a_macro(first.clone());
    quote!(#first, #copy)
}

#[rstest]
#[case::a_quoted_implementation_beside_implementations(
    quote!(),
    quote!(#[singleton(implementation = "Disk", implementations = [Disk])]),
    &["field 'config': implementation takes a type, not a string; write it unquoted: implementation = Disk", BOTH],
)]
#[case::implementation_twice_beside_implementations(
    quote!(),
    quote!(#[singleton(implementation = Disk, implementation = Disk, implementations = [Disk])]),
    &["field 'config': implementation is given more than once; give the field one type to build", BOTH],
)]
#[case::a_copy_with_a_bad_value_beside_an_unknown_setting(
    quote!(bogus = 1, concurrent_build = false, concurrent_build = maybe),
    quote!(#[singleton]),
    &[BOGUS, "the setting 'concurrent_build' is written more than once; keep one", "concurrent_build takes true or false, not maybe; write concurrent_build = true, or concurrent_build = false"],
)]
#[case::an_empty_field_defaults_copy_beside_an_unknown_setting(
    quote!(bogus = 1, field_defaults(async = true), field_defaults()),
    quote!(#[singleton]),
    &[BOGUS, "the setting 'field_defaults' is written more than once; keep one", "field_defaults() is empty, so it sets no default; a container can leave field_defaults out, or name a default in it, such as field_defaults(async = true)"],
)]
#[case::three_copies_on_the_container_and_on_a_field(
    quote!(crate = snapfit, crate = snapfit, crate = snapfit),
    quote!(#[singleton(build = default, build = default, build = default)]),
    &[UNKNOWN, CRATE_AGAIN, CRATE_AGAIN, BUILD_AGAIN, BUILD_AGAIN],
)]
#[case::the_container_s_settings_through_a_macro(
    through_a_macro(quote!(crate = snapfit, crate = snapfit)),
    quote!(#[singleton]),
    &[UNKNOWN, CRATE_AGAIN],
)]
#[case::a_container_copy_through_a_macro(
    a_copy_through_a_macro(quote!(crate = snapfit)),
    quote!(#[singleton]),
    &[UNKNOWN, CRATE_AGAIN],
)]
#[case::a_field_copy_through_a_macro(
    quote!(),
    { let settings = a_copy_through_a_macro(quote!(build = default)); quote!(#[singleton(#settings)]) },
    &[UNKNOWN, BUILD_AGAIN],
)]
#[case::a_context_copy_with_a_bad_value(
    quote!(),
    quote!(#[transient(context = &Request, context = impl Fn())]),
    &[UNKNOWN, "field 'config': 'impl Fn()' is not a type the container can name; write the type in full, such as context = &ReportRequest", "field 'config': context is given more than once; give the field one context"],
)]
#[case::an_error_copy_with_a_bad_value(
    quote!(),
    quote!(#[transient(fallible = true, error = Failed, error = impl Error)]),
    &[UNKNOWN, "field 'config': 'impl Error' is not a type the container can name; write the error type in full, without Self, such as error = OpenFailed", "field 'config': error is given more than once; give the field one error type"],
)]
#[case::concurrent_build_twice_with_nothing_async(
    quote!(concurrent_build = true, concurrent_build = true),
    quote!(#[singleton]),
    &["concurrent_build = true has nothing to build concurrently, because no field of 'App' is async", UNKNOWN, "the setting 'concurrent_build' is written more than once; keep one"],
)]
fn a_setting_written_again_is_refused_beside_every_other_mistake(
    #[case] args: TokenStream,
    #[case] field: TokenStream,
    #[case] expected: &[&str],
) {
    assert_eq!(errors(args, field), expected);
}

#[rstest]
#[case::a_field_that_does_not_read(
    quote! {
        pub struct App {
            #[singleton(bogus = 1)]
            config: Arc<Config>,
            #[singleton(build = default, build = default)]
            db: Arc<Database>,
        }
    },
    &[
        "field 'config': Unknown field: `bogus`. Available values: `async`, `build`, `context`, `deps`, `error`, `fallible`, `implementation`, `implementations`",
        CRATE_AGAIN,
        "field 'db': the setting 'build' is written more than once; keep one",
    ],
)]
#[case::a_tuple_struct(
    quote!(pub struct App(Arc<Config>);),
    &["tuple structs are not supported by #[container]; use named fields", CRATE_AGAIN],
)]
fn a_container_setting_written_again_is_refused_beside_a_struct_that_does_not_read(
    #[case] item: TokenStream,
    #[case] expected: &[&str],
) {
    let errors = compile_errors(&container_attribute(
        quote!(crate = snapfit, crate = snapfit),
        item,
    ));
    assert_eq!(errors, expected);
}

#[rstest]
#[case::alone(quote!(crate = snapfit, crate = snapfit), &[SECOND, CRATE_AGAIN])]
#[case::beside_an_unknown_setting(
    quote!(bogus = 1, crate = snapfit, crate = snapfit),
    &[SECOND, BOGUS, CRATE_AGAIN],
)]
fn the_macro_s_arguments_are_refused_beside_a_second_container_attribute(
    #[case] args: TokenStream,
    #[case] expected: &[&str],
) {
    let errors = compile_errors(&container_attribute(
        args,
        quote! {
            #[container]
            pub struct App {
                #[singleton]
                config: Arc<Config>,
            }
        },
    ));

    assert_eq!(errors, expected);
}
