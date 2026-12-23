//! Tests: `deps` given one list in square brackets, written in brackets
//! right after the word, is told to write that list.

use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::tests::messages_of;
use super::errors;
use crate::test_support::through_a_macro;

const IN_PARENTHESES: &str = "field 'exporter': 'deps([config])' writes its fields in parentheses; write them in square brackets: deps = [config]";

fn in_parentheses_through_a_macro() -> syn::Attribute {
    let list = through_a_macro(quote!([config]));
    parse_quote!(#[singleton(deps(#list))])
}

fn in_parentheses_through_a_macro_before_a_trailing_comma() -> syn::Attribute {
    let list = through_a_macro(quote!([config]));
    parse_quote!(#[singleton(deps(#list,))])
}

fn array_through_a_macro() -> syn::Attribute {
    let field = through_a_macro(quote!(config));
    let length = through_a_macro(quote!(4));
    parse_quote!(#[singleton(deps{#field; #length})])
}

fn in_square_brackets_through_a_macro() -> syn::Attribute {
    let list = through_a_macro(quote!([config]));
    parse_quote!(#[singleton(deps[#list])])
}

#[rstest]
#[case::in_parentheses(parse_quote!(#[singleton(deps([config]))]), IN_PARENTHESES)]
#[case::before_a_trailing_comma(
    parse_quote!(#[singleton(deps([config],))]),
    "field 'exporter': 'deps([config],)' writes its fields in parentheses; write them in square brackets: deps = [config]"
)]
#[case::in_square_brackets(
    parse_quote!(#[singleton(deps[[config, disk = folder_files]])]),
    "field 'exporter': 'deps[[config, disk = folder_files]]' leaves out the equals sign before its square brackets; write deps = [config, disk = folder_files]"
)]
#[case::in_braces(
    parse_quote!(#[singleton(deps{[config]})]),
    "field 'exporter': 'deps{[config]}' writes its fields in braces; write them in square brackets: deps = [config]"
)]
#[case::empty(
    parse_quote!(#[singleton(deps([]))]),
    "field 'exporter': 'deps([])' writes its fields in parentheses; write them in square brackets: deps = []"
)]
#[case::in_parentheses_through_a_macro(in_parentheses_through_a_macro(), IN_PARENTHESES)]
#[case::in_square_brackets_through_a_macro(
    in_square_brackets_through_a_macro(),
    "field 'exporter': 'deps[[config]]' leaves out the equals sign before its square brackets; write deps = [config]"
)]
#[case::two_lists(
    parse_quote!(#[singleton(deps([config], [disk]))]),
    "field 'exporter': 'deps([config], [disk])' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::a_list_beside_an_entry(
    parse_quote!(#[singleton(deps{config, [disk]})]),
    "field 'exporter': 'deps{config, [disk]}' writes square brackets inside its braces; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array(
    parse_quote!(#[singleton(deps([config; 4]))]),
    "field 'exporter': 'deps([config; 4])' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::a_list_inside_one_list(
    parse_quote!(#[singleton(deps([[config]]))]),
    "field 'exporter': 'deps([[config]])' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array_after_an_entry_inside_one_list(
    parse_quote!(#[singleton(deps([config, [u8; 4]]))]),
    "field 'exporter': 'deps([config, [u8; 4]])' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array_s_contents_in_parentheses(
    parse_quote!(#[singleton(deps(config; 4))]),
    "field 'exporter': 'deps(config; 4)' writes an array in parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array_s_contents_in_square_brackets(
    parse_quote!(#[singleton(deps[config; 4])]),
    "field 'exporter': 'deps[config; 4]' writes an array in square brackets; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array_s_contents_in_braces(
    parse_quote!(#[singleton(deps{config; 4})]),
    "field 'exporter': 'deps{config; 4}' writes an array in braces; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::an_array_s_contents_through_a_macro(
    array_through_a_macro(),
    "field 'exporter': 'deps{config; 4}' writes an array in braces; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::a_label_and_a_parent(
    parse_quote!(#[singleton(deps([disk = folder_files, parent(config)]))]),
    "field 'exporter': 'deps([disk = folder_files, parent(config)])' writes its fields in parentheses; write them in square brackets: deps = [disk = folder_files, parent(config)]"
)]
#[case::a_list_in_an_expression(
    parse_quote!(#[singleton(deps([config] + 1))]),
    "field 'exporter': 'deps([config] + 1)' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::one_list_before_two_commas(
    parse_quote!(#[singleton(deps([config],,))]),
    "field 'exporter': 'deps([config],,)' writes square brackets inside its parentheses; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
)]
#[case::through_a_macro_before_a_trailing_comma(
    in_parentheses_through_a_macro_before_a_trailing_comma(),
    "field 'exporter': 'deps([config],)' writes its fields in parentheses; write them in square brackets: deps = [config]"
)]
fn deps_given_lists_in_brackets_is_told_one_list_it_takes(
    #[case] attr: syn::Attribute,
    #[case] expected: &str,
) {
    assert_eq!(errors(attr), [expected]);
}

#[rstest]
#[case::an_expression(parse_quote!(#[singleton(deps(config + 1))]), "deps(config + 1)", "config + 1")]
#[case::an_expression_in_one_list(
    parse_quote!(#[singleton(deps{[config, disk + 1]})]),
    "deps{[config, disk + 1]}",
    "disk + 1"
)]
#[case::an_index_inside_one_list(parse_quote!(#[singleton(deps([config[0]]))]), "deps([config[0]])", "config[0]")]
fn deps_given_one_list_holding_no_field_is_asked_for_one_list_beside_the_entry_s_problem(
    #[case] attr: syn::Attribute,
    #[case] written: &str,
    #[case] entry: &str,
) {
    assert_eq!(
        errors(attr),
        [
            format!(
                "field 'exporter': '{written}' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
            ),
            format!(
                "field 'exporter': the deps entry '{entry}' is not the name of a field; write another field's name, such as config"
            ),
        ]
    );
}

#[test]
fn one_list_in_brackets_is_refused_beside_every_other_mistake() {
    let field: syn::Field = parse_quote!(
        #[singleton(deps([config]), deps{[disk]}, async[true], implementations{[Postgres]})]
        exporter: Exporter
    );
    assert_eq!(
        messages_of(&field),
        [
            "field 'exporter': async takes its value after '=', not in square brackets; write async = true, or async = false",
            IN_PARENTHESES,
            "field 'exporter': 'implementations{[Postgres]}' writes its types in braces; write them in square brackets: implementations = [Postgres]",
            "field 'exporter': the setting 'deps' is written more than once; keep one",
            "field 'exporter': 'deps{[disk]}' writes its fields in braces; write them in square brackets: deps = [disk]",
        ]
    );
}
