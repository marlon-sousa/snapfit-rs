use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use rstest::rstest;
use syn::parse_quote;

use super::super::parse_attribute;
use crate::domain::{
    Constructor, DomainErrors, Execution, Fallibility, FieldDefaults, FunctionName,
};
use crate::test_support::through_a_macro;

fn item() -> syn::ItemStruct {
    parse_quote! {
        struct App {
            #[singleton]
            config: Config,
        }
    }
}

fn field_defaults_of(args: TokenStream) -> FieldDefaults {
    parse_attribute(args, &item()).unwrap().field_defaults
}

fn errors_of(args: TokenStream) -> DomainErrors {
    parse_attribute(args, &item()).unwrap_err()
}

fn messages(args: TokenStream) -> Vec<String> {
    errors_of(args)
        .into_iter()
        .map(|error| error.to_string())
        .collect()
}

fn defaults(
    leaf: Constructor,
    execution: Option<Execution>,
    fallibility: Option<Fallibility>,
) -> FieldDefaults {
    let mut defaults = FieldDefaults::new();
    defaults.leaf = leaf;
    defaults.execution = execution;
    defaults.fallibility = fallibility;
    defaults
}

fn open() -> Constructor {
    Constructor::Named(FunctionName::new("open").unwrap())
}

#[rstest]
#[case::left_out(quote!(), defaults(Constructor::New, None, None))]
#[case::leaf_build_default(
    quote!(field_defaults(leaf_build = default)),
    defaults(Constructor::Default, None, None)
)]
#[case::leaf_build_constructor(
    quote!(field_defaults(leaf_build = constructor(open))),
    defaults(open(), None, None)
)]
#[case::every_setting(
    quote!(field_defaults(leaf_build = default, async = true, fallible = true)),
    defaults(Constructor::Default, Some(Execution::Async), Some(Fallibility::Fallible))
)]
#[case::false_values(
    quote!(field_defaults(async = false, fallible = false)),
    defaults(Constructor::New, Some(Execution::Sync), Some(Fallibility::Infallible))
)]
#[case::beside_crate(
    quote!(crate = snapfit, field_defaults(fallible = true)),
    defaults(Constructor::New, None, Some(Fallibility::Fallible))
)]
#[case::through_a_macro(
    { let defaults = through_a_macro(quote!(field_defaults(async = true))); quote!(#defaults) },
    defaults(Constructor::New, Some(Execution::Async), None)
)]
#[case::a_setting_through_a_macro(
    { let setting = through_a_macro(quote!(async = true)); quote!(field_defaults(#setting)) },
    defaults(Constructor::New, Some(Execution::Async), None)
)]
fn field_defaults_reads_each_of_its_settings(
    #[case] args: TokenStream,
    #[case] expected: FieldDefaults,
) {
    assert_eq!(field_defaults_of(args), expected);
}

#[test]
fn the_function_leaf_build_names_is_kept_as_written() {
    let declaration = parse_attribute(
        quote!(field_defaults(leaf_build = constructor(open))),
        &item(),
    )
    .unwrap();

    assert_eq!(
        declaration.syntax.leaf_constructor,
        Some(format_ident!("open"))
    );
}

#[rstest]
#[case::default(
    quote!(leaf_build = default),
    "the setting 'leaf_build' moved in snapfit 0.5.0 into field_defaults, beside the other defaults of the container's fields, where it is written field_defaults(leaf_build = default)"
)]
#[case::constructor(
    quote!(leaf_build = constructor(open)),
    "the setting 'leaf_build' moved in snapfit 0.5.0 into field_defaults, beside the other defaults of the container's fields, where it is written field_defaults(leaf_build = constructor(open))"
)]
#[case::bare(
    quote!(leaf_build),
    "the setting 'leaf_build' moved in snapfit 0.5.0 into field_defaults, beside the other defaults of the container's fields, where it is written field_defaults(leaf_build = default)"
)]
fn leaf_build_written_on_the_container_is_refused_in_its_new_spelling(
    #[case] args: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(messages(args), [expected]);
}

mod refusals;
