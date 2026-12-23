//! Tests: attribute values that a `macro_rules!` passes as `$e:expr`.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::*;
use super::sibling;
use crate::test_support::through_a_macro;

#[test]
fn a_build_passed_through_a_macro_is_read_as_if_written_by_hand() {
    let how = through_a_macro(quote!(default));
    let entry = through_a_macro(quote!(config));
    let meta = DependencyAttrMeta::from_tokens(
        Lifecycle::Singleton,
        quote!(deps = [#entry], build = #how),
    )
    .unwrap()
    .settings;

    assert_eq!(meta.deps.0, vec![sibling("config")]);
    assert_eq!(
        meta.build,
        Some(BuildMeta::Word {
            word: BuildWord::Default,
            written: quote::format_ident!("default"),
        })
    );
}

#[test]
fn every_part_of_a_value_passed_through_a_macro_is_read_as_if_written_by_hand() {
    let parent = through_a_macro(quote!(AppContainer));
    let container = ContainerAttrMeta::from_tokens(quote!(parent = #parent))
        .unwrap()
        .settings;
    let function = through_a_macro(quote!(connect));
    let label = through_a_macro(quote!(disk));
    let field = through_a_macro(quote!(folder_files));
    let dependency = DependencyAttrMeta::from_tokens(
        Lifecycle::Singleton,
        quote!(
            deps = [#label = #field],
            build = constructor(#function)
        ),
    )
    .unwrap()
    .settings;

    assert_eq!(
        container.parent,
        Some(Enclosable::Value(ParentTypeMeta::Named(
            "AppContainer".to_string()
        )))
    );
    assert_eq!(
        dependency.deps.0,
        vec![Ok(PrerequisiteMeta::Labelled {
            label: quote::format_ident!("disk"),
            name: "folder_files".to_string(),
        })]
    );
    assert_eq!(
        dependency.build,
        Some(BuildMeta::Constructor(FunctionNameMeta::Bare(
            quote::format_ident!("connect")
        )))
    );
}

#[test]
fn builder_settings_passed_through_a_macro_are_read_as_if_written_by_hand() {
    let setting = through_a_macro(quote!(start = draft));
    let meta =
        DependencyAttrMeta::from_tokens(Lifecycle::Singleton, quote!(build = builder(#setting)))
            .unwrap()
            .settings;

    assert_eq!(
        meta.build,
        Some(BuildMeta::Builder {
            word: quote::format_ident!("builder"),
            settings: vec![parse_quote!(start = draft)],
        })
    );
}

#[test]
fn a_parent_dependency_passed_through_a_macro_is_read_as_if_written_by_hand() {
    let parent = through_a_macro(quote!(db));
    let meta =
        DependencyAttrMeta::from_tokens(Lifecycle::Singleton, quote!(deps = [parent(#parent)]))
            .unwrap()
            .settings;

    assert_eq!(meta.deps.0, vec![Ok(PrerequisiteMeta::Parent("db".into()))]);
}

/// A field attribute's settings with `value`, passed as `$v:expr`, right
/// after `word`, and the same settings written by hand.
fn field_through_a_macro_and_by_hand(
    word: TokenStream,
    value: TokenStream,
) -> [Result<DependencyAttrMeta, String>; 2] {
    let passed = through_a_macro(value.clone());
    [quote!(#word #passed), quote!(#word #value)].map(read_field)
}

fn read_field(tokens: TokenStream) -> Result<DependencyAttrMeta, String> {
    DependencyAttrMeta::from_tokens(Lifecycle::Singleton, tokens)
        .map(|read| read.settings)
        .map_err(|unreadable| format!("{unreadable:?}"))
}

#[rstest]
#[case::async_in_parentheses(quote!(async), quote!((true)))]
#[case::async_in_square_brackets(quote!(async), quote!([true]))]
#[case::fallible_in_braces(quote!(fallible), quote!({ true }))]
#[case::deps_in_square_brackets(quote!(deps), quote!([config]))]
#[case::deps_in_parentheses(quote!(deps), quote!((config)))]
#[case::build_in_parentheses(quote!(build), quote!((default)))]
#[case::implementation_in_braces(quote!(implementation), quote!({ Disk }))]
#[case::context_in_square_brackets(quote!(context), quote!([Config]))]
#[case::error_in_square_brackets(quote!(error), quote!([E]))]
#[case::implementations_in_braces(quote!(implementations), quote!({ Config }))]
fn a_setting_whose_brackets_a_macro_passes_is_read_as_if_written_by_hand(
    #[case] word: TokenStream,
    #[case] value: TokenStream,
) {
    let [passed, by_hand] = field_through_a_macro_and_by_hand(word, value);
    assert_eq!(passed, by_hand);
}

#[test]
fn a_build_in_braces_a_macro_passes_is_read_as_if_written_by_hand() {
    let build = through_a_macro(quote!(constructor { open }));
    let [passed, by_hand] =
        [quote!(build = #build), quote!(build = constructor { open })].map(read_field);
    assert_eq!(passed, by_hand);
    assert!(matches!(
        passed,
        Ok(DependencyAttrMeta {
            build: Some(BuildMeta::Braced { .. }),
            ..
        })
    ));
}

#[test]
fn brackets_a_macro_passes_before_an_equals_sign_are_refused_as_when_written_by_hand() {
    let brackets = through_a_macro(quote!([Config]));
    let [passed, by_hand] = [
        quote!(context #brackets = Config),
        quote!(context[Config] = Config),
    ]
    .map(read_field);
    assert_eq!(passed, by_hand);
    assert!(passed.is_err_and(|refused| refused.contains("EnclosedAndAssigned")));
}

#[test]
fn a_type_a_macro_passes_inside_brackets_is_refused_as_when_written_by_hand() {
    let ty = through_a_macro(quote!(Vec<u8>));
    let [passed, by_hand] = [
        quote!(context[#ty] = #ty, fallible = maybe),
        quote!(context[Vec<u8>] = Vec<u8>, fallible = maybe),
    ]
    .map(read_field);
    assert_eq!(passed, by_hand);
    assert!(passed.is_err_and(|refused| refused.contains("EnclosedAndAssigned")));
}

#[rstest]
#[case::build_in_parentheses(quote!(build(default)))]
#[case::build_in_braces(quote!(build = constructor { open }))]
fn a_whole_field_setting_a_macro_passes_is_read_as_if_written_by_hand(
    #[case] setting: TokenStream,
) {
    let passed = through_a_macro(setting.clone());
    assert_eq!(read_field(passed), read_field(setting));
}

#[test]
fn a_shape_a_macro_passes_beside_a_copy_is_refused_and_its_copy_written_again() {
    let brackets = through_a_macro(quote!([true]));
    let [passed, by_hand] = [
        quote!(fallible #brackets = true, fallible = true),
        quote!(fallible[true] = true, fallible = true),
    ]
    .map(read_field);
    assert_eq!(passed, by_hand);
    assert!(passed.is_err_and(|refused| refused.contains("RepeatedSetting(\"fallible\")")));
}
