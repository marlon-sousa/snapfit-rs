//! Tests: `deps` whose brackets, or the one list they hold, hold an
//! entry `deps` does not take is asked for one list, never told to copy
//! that entry, which is refused as an entry of `deps = [...]` would be,
//! while entries it takes, however written, such as a quoted or raw name,
//! are still copied.

use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::tests::messages_of;
use super::errors;
use crate::test_support::through_a_macro;

fn through_a_macro_in_parentheses() -> syn::Attribute {
    let entry = through_a_macro(quote!(config + 1));
    parse_quote!(#[singleton(deps(#entry))])
}

fn a_list_through_a_macro_in_braces() -> syn::Attribute {
    let list = through_a_macro(quote!([config, disk + 1]));
    parse_quote!(#[singleton(deps{#list})])
}

fn asked_for_one_list(written: &str) -> String {
    format!(
        "field 'exporter': '{written}' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]"
    )
}

#[rstest]
#[case::through_a_macro(
    through_a_macro_in_parentheses(),
    "deps(config + 1)",
    "the deps entry 'config + 1' is not the name of a field; write another field's name, such as config"
)]
#[case::a_list_through_a_macro(
    a_list_through_a_macro_in_braces(),
    "deps{[config, disk + 1]}",
    "the deps entry 'disk + 1' is not the name of a field; write another field's name, such as config"
)]
#[case::a_parent_of_two(
    parse_quote!(#[singleton(deps(parent(a, b)))]),
    "deps(parent(a, b))",
    "the deps entry 'parent(a, b)' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet"
)]
#[case::a_path_as_a_label(
    parse_quote!(#[singleton(deps{a::b = config})]),
    "deps{a::b = config}",
    "the deps entry 'a::b = config' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files"
)]
fn deps_given_an_entry_it_does_not_take_in_brackets_is_asked_for_one_list_and_told_the_entry_s_problem(
    #[case] attr: syn::Attribute,
    #[case] written: &str,
    #[case] entry: &str,
) {
    assert_eq!(
        errors(attr),
        [
            asked_for_one_list(written),
            format!("field 'exporter': {entry}")
        ]
    );
}

#[rstest]
#[case::two_commas(parse_quote!(#[singleton(deps(config,,))]), "deps(config,,)")]
#[case::a_lone_comma(parse_quote!(#[singleton(deps(,))]), "deps(,)")]
fn deps_whose_brackets_read_as_no_entries_is_only_asked_for_one_list(
    #[case] attr: syn::Attribute,
    #[case] written: &str,
) {
    assert_eq!(errors(attr), [asked_for_one_list(written)]);
}

#[rstest]
#[case::a_quoted_name(parse_quote!(#[singleton(deps("config"))]), "deps(\"config\")", "\"config\"")]
#[case::a_raw_name(parse_quote!(#[singleton(deps(r#type))]), "deps(r#type)", "r#type")]
fn deps_given_entries_it_reads_in_parentheses_is_told_to_copy_them(
    #[case] attr: syn::Attribute,
    #[case] written: &str,
    #[case] entries: &str,
) {
    assert_eq!(
        errors(attr),
        [format!(
            "field 'exporter': '{written}' writes its fields in parentheses; write them in square brackets: deps = [{entries}]"
        )]
    );
}

#[test]
fn an_entry_deps_does_not_take_is_refused_beside_every_other_mistake() {
    let field: syn::Field = parse_quote!(
        #[singleton(deps(config + 1), async[true], implementations([dyn Reader]), deps(disk + 1))]
        exporter: Exporter
    );

    assert_eq!(
        messages_of(&field),
        [
            "field 'exporter': 'deps(config + 1)' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]",
            "field 'exporter': the deps entry 'config + 1' is not the name of a field; write another field's name, such as config",
            "field 'exporter': async takes its value after '=', not in square brackets; write async = true, or async = false",
            "field 'exporter': 'implementations([dyn Reader])' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]",
            "field 'exporter': 'dyn Reader' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]",
            "field 'exporter': the setting 'deps' is written more than once; keep one",
            "field 'exporter': 'deps(disk + 1)' holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]",
            "field 'exporter': the deps entry 'disk + 1' is not the name of a field; write another field's name, such as config",
        ]
    );
}
