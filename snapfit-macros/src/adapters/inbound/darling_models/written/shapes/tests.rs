use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;
use crate::domain::Lifecycle;

fn words(setting: TokenStream, list: SettingList) -> Option<String> {
    refused_shape(&setting, list).map(|problem| problem.to_string())
}

#[rstest]
#[case::square_brackets(quote!(context[Config] = Config),
    "'context[Config] = Config' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::parentheses_on_a_list(quote!(deps(a) = [b]),
    "'deps(a) = [b]' writes its value both in parentheses and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::braces_and_nothing_after(quote!(fallible{true} =),
    "'fallible{true} =' writes its value in braces and nothing after its equals sign; write the value after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::field_defaults(quote!(field_defaults(fallible = true) = x),
    "'field_defaults(fallible = true) = x' writes field_defaults both in parentheses and after an equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)",
    SettingList::Container
)]
#[case::field_defaults_and_nothing_after(quote!(field_defaults(fallible = true) =),
    "'field_defaults(fallible = true) =' writes field_defaults in parentheses and nothing after its equals sign; write its settings once, in parentheses, such as field_defaults(fallible = true)",
    SettingList::Container
)]
#[case::empty_brackets(quote!(context[] = u8),
    "'context[] = u8' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::raw_word(quote!(r#deps(a) = di),
    "'deps(a) = di' writes its value both in parentheses and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::root_path(quote!(implementation[::db::Pg] = ::db::Pg),
    "'implementation[::db::Pg] = ::db::Pg' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::unknown_word(quote!(foo[a] = b),
    "'foo[a] = b' writes its value both in square brackets and after an equals sign; write it once, after the equals sign",
    SettingList::Field(Lifecycle::Singleton)
)]
fn brackets_then_an_equals_sign_are_told_to_keep_one(
    #[case] setting: TokenStream,
    #[case] expected: &str,
    #[case] list: SettingList,
) {
    assert_eq!(words(setting, list).as_deref(), Some(expected));
}

#[rstest]
#[case::builder(quote!(build = builder{start = open}),
    "'build = builder{start = open}' writes what builder takes in braces; write it in parentheses: build = builder(start = open)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::constructor_in_a_leaf_build(quote!(leaf_build = constructor{"open"}),
    "'leaf_build = constructor{\"open\"}' writes what constructor takes in braces; write leaf_build = default, or leaf_build = constructor(open)",
    SettingList::FieldDefaults
)]
#[case::raw_words(quote!(r#build = r#builder{r#start = open}),
    "'build = builder{r#start = open}' writes what builder takes in braces; write it in parentheses: build = builder(r#start = open)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::builder_in_a_leaf_build(quote!(leaf_build = builder{start = open}),
    "'leaf_build = builder{start = open}' writes what builder takes in braces; write leaf_build = default, or leaf_build = constructor(open)",
    SettingList::FieldDefaults
)]
#[case::a_field_written_with_a_colon(quote!(build = builder{start: open}),
    "'build = builder{start: open}' writes what builder takes in braces; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::builder_with_a_setting_it_refuses(quote!(build = builder{foo = bar}),
    "'build = builder{foo = bar}' writes what builder takes in braces; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::two_functions(quote!(build = constructor{a, b}),
    "'build = constructor{a, b}' writes what constructor takes in braces; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::empty_braces(quote!(build = constructor{}),
    "'build = constructor{}' writes what constructor takes in braces; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
fn a_build_word_followed_by_braces_is_told_to_use_parentheses(
    #[case] setting: TokenStream,
    #[case] expected: &str,
    #[case] list: SettingList,
) {
    assert_eq!(words(setting, list).as_deref(), Some(expected));
}

#[rstest]
#[case::a_word_that_takes_nothing(quote!(build = default{a = b}),
    "'build = default{a = b}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::an_unknown_word(quote!(build = foo{=}),
    "'build = foo{=}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::raw_word(
    quote!(build = r#factory{a = b}),
    "'build = factory{a = b}' is not a way of building; write build = default, build = factory, build = builder, or build = constructor(connect)",
    SettingList::Field(Lifecycle::Singleton)
)]
#[case::a_leaf_build_word_that_takes_nothing(quote!(leaf_build = factory{x = y}),
    "'leaf_build = factory{x = y}' is not a way of building; write leaf_build = default, or leaf_build = constructor(open)",
    SettingList::FieldDefaults
)]
fn another_word_followed_by_braces_is_no_way_of_building(
    #[case] setting: TokenStream,
    #[case] expected: &str,
    #[case] list: SettingList,
) {
    assert_eq!(words(setting, list).as_deref(), Some(expected));
}

#[rstest]
#[case::another_setting_in_braces(quote!(crate = snapfit{x}))]
#[case::braces_then_more(quote!(build = builder{start = open} + 1))]
#[case::a_value_syn_cannot_read(quote!(async = true false))]
#[case::no_word(quote!([a] = b))]
#[case::empty(quote!())]
#[case::brackets_then_a_comparison(quote!(deps[config] == [x]))]
#[case::brackets_then_an_arrow(quote!(context[a] => b))]
#[case::field_defaults_then_a_comparison(quote!(field_defaults(fallible = true) == x))]
#[case::braces_after_a_comparison(quote!(build == builder{start = open}))]
fn any_other_shape_is_left_to_syn(#[case] setting: TokenStream) {
    assert_eq!(
        words(setting, SettingList::Field(Lifecycle::Singleton)),
        None
    );
}

#[rstest]
#[case::a_build_in_field_defaults(quote!(build = builder{start = open}), SettingList::FieldDefaults, "field_defaults takes no setting build; leave it out")]
#[case::a_build_on_the_container(quote!(build = foo{a = b}), SettingList::Container, "#[container(...)] takes no setting build; leave it out")]
#[case::a_leaf_build_on_a_field(quote!(leaf_build = constructor{start = open}), SettingList::Field(Lifecycle::Singleton), "a field's attribute takes no setting leaf_build; leave it out")]
#[case::field_defaults_on_a_field(quote!(field_defaults(fallible = true) = x), SettingList::Field(Lifecycle::Singleton), "a field's attribute takes no setting field_defaults; leave it out")]
#[case::empty_field_defaults_on_a_field(quote!(field_defaults() =), SettingList::Field(Lifecycle::Singleton), "a field's attribute takes no setting field_defaults; leave it out")]
#[case::field_defaults_inside_field_defaults(quote!(field_defaults() = x), SettingList::FieldDefaults, "field_defaults takes no setting field_defaults; leave it out")]
fn a_shape_naming_a_setting_its_list_does_not_take_is_told_to_leave_it_out(
    #[case] setting: TokenStream,
    #[case] list: SettingList,
    #[case] expected: &str,
) {
    assert_eq!(words(setting, list).as_deref(), Some(expected));
}

#[rstest]
#[case::constructor_in_braces(quote!(leaf_build = constructor{start = open}))]
#[case::builder_in_braces(quote!(leaf_build = builder{start = open}))]
#[case::another_word_in_braces(quote!(leaf_build = factory{x = y}))]
fn a_leaf_build_on_the_container_is_told_to_write_it_in_field_defaults(
    #[case] setting: TokenStream,
) {
    assert_eq!(
        words(setting, SettingList::Container).as_deref(),
        Some(
            "#[container(...)] takes leaf_build only inside field_defaults; write it there, such as field_defaults(leaf_build = constructor(open))"
        )
    );
}
