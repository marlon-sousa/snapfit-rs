use darling::{FromMeta, ast::NestedMeta};
use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::super::darling_models::{DependencyAttrMeta, FieldDefaultSettingsMeta};
use super::super::{field_construction, leaf_build};
use crate::domain::{DependencyName, Lifecycle};

/// The words refusing `#[singleton(<setting>)]` on a field named `db`.
fn field_message(setting: TokenStream) -> String {
    let attr: syn::Attribute = syn::parse_quote!(#[singleton(#setting)]);
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap();
    field_construction(&DependencyName::new("db").unwrap(), meta.settings.build)
        .unwrap_err()
        .to_string()
}

/// The words refusing `<setting>` inside the container's `field_defaults(...)`.
fn leaf_message(setting: TokenStream) -> String {
    let settings = NestedMeta::parse_meta_list(setting).unwrap();
    let meta = FieldDefaultSettingsMeta::from_list(&settings).unwrap();
    leaf_build(meta.leaf_build).unwrap_err().to_string()
}

const EVERY_BUILD: &str =
    "build = default, build = factory, build = builder, or build = constructor(connect)";

#[rstest]
#[case::default_in_parentheses(quote!(build(default)), "parentheses", "build = default")]
#[case::factory_in_square_brackets(quote!(build[factory]), "square brackets", "build = factory")]
#[case::builder_in_braces(quote!(build{builder}), "braces", "build = builder")]
#[case::builder_with_settings(
    quote!(build(builder(r#start = open))),
    "parentheses",
    "build = builder(start = open)"
)]
#[case::constructor(quote!(build[constructor(open)]), "square brackets", "build = constructor(open)")]
#[case::raw_word(quote!(r#build(r#default)), "parentheses", "build = default")]
#[case::empty(quote!(build()), "parentheses", EVERY_BUILD)]
#[case::grouped(quote!(build((default))), "parentheses", EVERY_BUILD)]
#[case::constructor_without_name(quote!(build(constructor)), "parentheses", EVERY_BUILD)]
#[case::unknown_word(quote!(build[factroy]), "square brackets", EVERY_BUILD)]
#[case::quoted(quote!(build("default")), "parentheses", EVERY_BUILD)]
#[case::two_builds(quote!(build(default, factory)), "parentheses", EVERY_BUILD)]
#[case::constructor_in_braces(quote!(build(constructor{open})), "parentheses", EVERY_BUILD)]
#[case::builder_with_a_setting_it_refuses(quote!(build(builder(foo))), "parentheses", EVERY_BUILD)]
#[case::builder_with_start_twice(
    quote!(build(builder(start = a, start = b))),
    "parentheses",
    EVERY_BUILD
)]
#[case::builder_in_braces_in_brackets(
    quote!(build[builder{start = open}]),
    "square brackets",
    EVERY_BUILD
)]
fn a_build_in_brackets_is_told_to_write_it_after_an_equals_sign(
    #[case] setting: TokenStream,
    #[case] brackets: &str,
    #[case] write: &str,
) {
    assert_eq!(
        field_message(setting),
        format!("build on field 'db' takes its value after '=', not in {brackets}; write {write}")
    );
}

const EVERY_LEAF_BUILD: &str = "leaf_build = default, or leaf_build = constructor(open)";

#[rstest]
#[case::default_in_square_brackets(
    quote!(leaf_build[default]),
    "square brackets",
    "leaf_build = default"
)]
#[case::constructor_in_parentheses(
    quote!(leaf_build(constructor(open))),
    "parentheses",
    "leaf_build = constructor(open)"
)]
#[case::empty(quote!(leaf_build{}), "braces", EVERY_LEAF_BUILD)]
#[case::factory(quote!(leaf_build(factory)), "parentheses", EVERY_LEAF_BUILD)]
#[case::builder(quote!(leaf_build[builder]), "square brackets", EVERY_LEAF_BUILD)]
fn a_leaf_build_in_brackets_is_told_to_write_it_after_an_equals_sign(
    #[case] setting: TokenStream,
    #[case] brackets: &str,
    #[case] write: &str,
) {
    assert_eq!(
        leaf_message(setting),
        format!("leaf_build takes its value after '=', not in {brackets}; write {write}")
    );
}

#[rstest]
#[case::constructor(quote!(build = constructor{open}), "constructor{open}", "it in parentheses: build = constructor(open)")]
#[case::builder_with_a_field(quote!(build = builder{start}), "builder{start}", EVERY_BUILD)]
#[case::raw_word(quote!(build = r#constructor{open}), "constructor{open}", "it in parentheses: build = constructor(open)")]
#[case::empty(quote!(build = constructor{}), "constructor{}", EVERY_BUILD)]
#[case::builder_empty(quote!(build = builder{}), "builder{}", "it in parentheses: build = builder()")]
#[case::builder_with_a_colon(quote!(build = builder{start: open}), "builder{start : open}", EVERY_BUILD)]
fn a_build_word_followed_by_braces_syn_reads_is_told_to_use_parentheses(
    #[case] setting: TokenStream,
    #[case] braced: &str,
    #[case] write: &str,
) {
    let word = braced.split('{').next().unwrap();
    assert_eq!(
        field_message(setting),
        format!("field 'db': 'build = {braced}' writes what {word} takes in braces; write {write}")
    );
}

#[rstest]
#[case::default(quote!(build = default{}), "default{}")]
#[case::factory(quote!(build = factory{x}), "factory{x}")]
#[case::unknown_word(quote!(build = foo{x}), "foo{x}")]
#[case::raw_word(quote!(build = r#factory{x}), "factory{x}")]
fn another_word_followed_by_braces_is_no_way_of_building(
    #[case] setting: TokenStream,
    #[case] braced: &str,
) {
    assert_eq!(
        field_message(setting),
        format!("field 'db': 'build = {braced}' is not a way of building; write {EVERY_BUILD}")
    );
}

#[test]
fn a_leaf_build_word_followed_by_braces_that_builds_nothing_is_no_way_of_building() {
    assert_eq!(
        leaf_message(quote!(leaf_build = factory { x })),
        "'leaf_build = factory{x}' is not a way of building; write leaf_build = default, or leaf_build = constructor(open)"
    );
}

#[test]
fn a_leaf_build_builder_followed_by_braces_is_told_every_way_to_build_a_leaf() {
    assert_eq!(
        leaf_message(quote!(leaf_build = builder { start })),
        "'leaf_build = builder{start}' writes what builder takes in braces; write leaf_build = default, or leaf_build = constructor(open)"
    );
}

#[test]
fn a_leaf_build_word_followed_by_braces_syn_reads_is_told_to_use_parentheses() {
    assert_eq!(
        leaf_message(quote!(leaf_build = constructor { open })),
        "'leaf_build = constructor{open}' writes what constructor takes in braces; write it in parentheses: leaf_build = constructor(open)"
    );
}

#[test]
fn a_path_followed_by_braces_is_quoted_compactly_as_no_way_of_building() {
    assert_eq!(
        field_message(quote!(build = a::b { x })),
        format!(
            "build = a::b {{ x }} on field 'db' is not a way to build a field; write {EVERY_BUILD}"
        )
    );
}
