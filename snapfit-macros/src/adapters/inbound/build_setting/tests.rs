use darling::{FromMeta, ast::NestedMeta};
use quote::format_ident;
use rstest::rstest;
use syn::parse_quote;

use super::super::darling_models::{DependencyAttrMeta, FieldDefaultSettingsMeta};
use super::*;
use crate::domain::Lifecycle;

type FieldBuild = Result<WrittenBuild, DomainError>;

/// `build = ...` of a `#[singleton(...)]` on a field named `db`.
fn field_build(attr: syn::Attribute) -> FieldBuild {
    let read = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap();
    field_construction(&DependencyName::new("db").unwrap(), read.settings.build)
}

fn message(attr: syn::Attribute) -> String {
    field_build(attr).unwrap_err().to_string()
}

/// `leaf_build = ...` inside the container's `field_defaults(...)`.
fn leaf(build: syn::Expr) -> Result<LeafBuild, DomainError> {
    let settings = NestedMeta::parse_meta_list(quote::quote!(leaf_build = #build)).unwrap();
    let meta = FieldDefaultSettingsMeta::from_list(&settings).unwrap();
    leaf_build(meta.leaf_build)
}

#[rstest]
#[case::bare(parse_quote!(#[singleton]), None)]
#[case::default(
    parse_quote!(#[singleton(build = default)]),
    Some(Construction::Constructor(Constructor::Default))
)]
#[case::factory(
    parse_quote!(#[transient(deps = [config], build = factory)]),
    Some(Construction::Factory)
)]
#[case::raw_default(
    parse_quote!(#[singleton(build = r#default)]),
    Some(Construction::Constructor(Constructor::Default))
)]
#[case::raw_factory(
    parse_quote!(#[transient(deps = [config], build = r#factory)]),
    Some(Construction::Factory)
)]
fn each_build_word_reads_as_its_way_of_building(
    #[case] attr: syn::Attribute,
    #[case] construction: Option<Construction>,
) {
    assert_eq!(
        field_build(attr).unwrap(),
        WrittenBuild {
            construction,
            ..WrittenBuild::default()
        }
    );
}

#[test]
fn a_named_constructor_keeps_the_user_s_own_token() {
    let WrittenBuild {
        construction,
        constructor,
        builder,
    } = field_build(parse_quote!(#[singleton(build = constructor(connect))])).unwrap();

    assert_eq!(
        construction,
        Some(Construction::Constructor(Constructor::Named(
            FunctionName::new("connect").unwrap()
        )))
    );
    assert_eq!(constructor, Some(format_ident!("connect")));
    assert_eq!(builder, None);
}

#[rstest]
#[case::misspelt(
    parse_quote!(#[singleton(build = factroy)]),
    "build = factroy on field 'db' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(factroy) to call a function of that name"
)]
#[case::quoted_factory(
    parse_quote!(#[singleton(build = "factory")]),
    "build \"factory\" on field 'db' must be written without quotes: build = factory"
)]
#[case::quoted_default(
    parse_quote!(#[singleton(build = "default")]),
    "build \"default\" on field 'db' must be written without quotes: build = default"
)]
#[case::path(
    parse_quote!(#[singleton(build = Db::connect)]),
    "build = Db :: connect on field 'db' is not a way to build a field; write build = default, build = factory, build = builder, or build = constructor(connect)"
)]
#[case::constructor_without_a_name(
    parse_quote!(#[singleton(build = constructor)]),
    "build = constructor on field 'db' needs the function's name, such as build = constructor(connect)"
)]
#[case::constructor_with_empty_brackets(
    parse_quote!(#[singleton(build = constructor())]),
    "build = constructor on field 'db' needs the function's name, such as build = constructor(connect)"
)]
#[case::constructor_with_empty_quotes(
    parse_quote!(#[singleton(build = constructor(""))]),
    "build = constructor on field 'db' needs the function's name, such as build = constructor(connect)"
)]
#[case::constructor_with_blank_quotes(
    parse_quote!(#[singleton(build = constructor("   "))]),
    "build = constructor on field 'db' needs the function's name, such as build = constructor(connect)"
)]
fn a_build_value_that_is_no_way_of_building_is_refused_with_what_to_write(
    #[case] attr: syn::Attribute,
    #[case] expected: &str,
) {
    assert_eq!(message(attr), expected);
}

#[test]
fn a_quoted_function_name_is_refused_with_its_bare_spelling() {
    assert_eq!(
        message(parse_quote!(#[singleton(build = constructor("connect"))])),
        "constructor \"connect\" on field 'db' must be written without quotes: build = constructor(connect)"
    );
}

#[rstest]
#[case::quoted_call(parse_quote!(#[singleton(build = constructor("connect()"))]), "connect()")]
#[case::call(parse_quote!(#[singleton(build = constructor(connect()))]), "connect ()")]
#[case::path(parse_quote!(#[singleton(build = constructor(Db::connect))]), "Db :: connect")]
#[case::two_names(parse_quote!(#[singleton(build = constructor(open, connect))]), "open , connect")]
fn a_constructor_that_names_no_function_is_refused(
    #[case] attr: syn::Attribute,
    #[case] shown: &str,
) {
    assert_eq!(
        message(attr),
        format!(
            "constructor '{shown}' on field 'db' must be a function name, such as build = constructor(connect)"
        )
    );
}

#[test]
fn a_leaf_build_left_out_builds_each_leaf_with_new() {
    assert_eq!(leaf_build(None), Ok(LeafBuild::new(Constructor::New, None)));
}

#[rstest]
#[case::default(parse_quote!(default), LeafBuild::new(Constructor::Default, None))]
#[case::raw_default(parse_quote!(r#default), LeafBuild::new(Constructor::Default, None))]
#[case::raw_constructor(
    parse_quote!(r#constructor(open)),
    LeafBuild::new(
        Constructor::Named(FunctionName::new("open").unwrap()),
        Some(format_ident!("open"))
    )
)]
#[case::constructor(
    parse_quote!(constructor(open)),
    LeafBuild::new(
        Constructor::Named(FunctionName::new("open").unwrap()),
        Some(format_ident!("open"))
    )
)]
fn leaf_build_takes_default_or_a_constructor(
    #[case] build: syn::Expr,
    #[case] expected: LeafBuild,
) {
    assert_eq!(leaf(build), Ok(expected));
}

#[rstest]
#[case::factory(parse_quote!(factory), "factory")]
#[case::builder(parse_quote!(builder), "builder")]
#[case::raw_factory(parse_quote!(r#factory), "factory")]
#[case::raw_builder_key(parse_quote!(r#builder(r#start = begin)), "builder(start = begin)")]
#[case::raw_unknown_key(parse_quote!(r#builder(r#strat = begin)), "builder(r#strat = begin)")]
#[case::quoted(parse_quote!("default"), "\"default\"")]
#[case::constructor_path(parse_quote!(constructor(Db::open)), "constructor(Db :: open)")]
#[case::constructor_without_name(parse_quote!(constructor()), "constructor()")]
fn leaf_build_refuses_anything_but_default_or_a_constructor(
    #[case] build: syn::Expr,
    #[case] written: &str,
) {
    assert_eq!(
        leaf(build),
        Err(DomainError::Build(BuildProblem::InvalidLeafBuild {
            written: written.to_string()
        }))
    );
}

#[test]
fn a_leaf_build_with_no_value_is_refused_as_needing_one() {
    assert_eq!(
        leaf_build(Some(BuildMeta::Bare)),
        Err(BuildProblem::BareLeafBuild.into())
    );
}
