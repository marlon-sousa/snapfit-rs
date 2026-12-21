//! Tests: the entries brackets right after `deps` hold are read as those
//! of `deps = [...]`, so that the field keeps them beside the refusal of
//! the brackets, and each entry's own problem is reported beside it.

use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::super::darling_models::DependencyAttrMeta;
use super::super::{DependencyName, Prerequisite, SetterName, read_deps};
use super::errors;
use crate::domain::Lifecycle;
use crate::test_support::through_a_macro;

/// The siblings read from the field's `deps`, with the message of each
/// refusal beside them.
fn read(attr: syn::Attribute) -> (Vec<Prerequisite>, Vec<String>) {
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr)
        .unwrap()
        .settings;
    let (deps, refused) = read_deps(&DependencyName::new("exporter").unwrap(), meta.deps)
        .unwrap()
        .into_parts();
    let refused = refused.iter().map(ToString::to_string).collect();
    (deps.siblings, refused)
}

fn sibling(name: &str) -> Prerequisite {
    Prerequisite::new(DependencyName::new(name).unwrap())
}

fn in_braces_through_a_macro() -> syn::Attribute {
    let config = through_a_macro(quote!(config));
    let disk = through_a_macro(quote!(disk));
    parse_quote!(#[singleton(deps{#config, #disk})])
}

#[rstest]
#[case::in_parentheses(
    parse_quote!(#[singleton(deps(config, disk))]),
    "'deps(config, disk)' writes its fields in parentheses; write them in square brackets: deps = [config, disk]"
)]
#[case::in_square_brackets(
    parse_quote!(#[singleton(deps[config, disk])]),
    "'deps[config, disk]' leaves out the equals sign before its square brackets; write deps = [config, disk]"
)]
#[case::one_list_in_braces(
    parse_quote!(#[singleton(deps{[config, disk],})]),
    "'deps{[config, disk],}' writes its fields in braces; write them in square brackets: deps = [config, disk]"
)]
#[case::through_a_macro(
    in_braces_through_a_macro(),
    "'deps{config, disk}' writes its fields in braces; write them in square brackets: deps = [config, disk]"
)]
fn entries_in_brackets_are_kept_beside_the_refusal_of_the_brackets(
    #[case] attr: syn::Attribute,
    #[case] refusal: &str,
) {
    assert_eq!(
        read(attr),
        (
            vec![sibling("config"), sibling("disk")],
            vec![format!("field 'exporter': {refusal}")]
        )
    );
}

#[test]
fn empty_brackets_keep_no_entry_beside_their_refusal() {
    assert_eq!(
        read(parse_quote!(#[singleton(deps())])),
        (
            Vec::new(),
            vec!["field 'exporter': 'deps()' writes its fields in parentheses; write them in square brackets: deps = []".to_owned()]
        )
    );
}

const ASKED_FOR_ONE_LIST: &str = "holds an entry that is no field; write the fields in one list in square brackets after an equals sign, such as deps = [config]";

#[rstest]
#[case::a_blank_name_in_one_list(
    parse_quote!(#[singleton(deps{[config, ""]})]),
    "deps{[config, \"\"]}",
    &["a name in the attribute cannot be blank"]
)]
#[case::several_mistakes(
    parse_quote!(#[singleton(deps[config + 1, a::b = config, parent()])]),
    "deps[config + 1, a::b = config, parent()]",
    &[
        "the deps entry 'config + 1' is not the name of a field; write another field's name, such as config",
        "the deps entry 'a::b = config' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files",
        "the deps entry 'parent()' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet",
    ]
)]
fn each_entry_in_brackets_that_names_no_field_is_refused_after_the_brackets(
    #[case] attr: syn::Attribute,
    #[case] written: &str,
    #[case] entries: &[&str],
) {
    let brackets = format!("field 'exporter': '{written}' {ASKED_FOR_ONE_LIST}");
    let entries = entries.iter().copied().map(about_the_field);
    assert_eq!(
        errors(attr),
        std::iter::once(brackets).chain(entries).collect::<Vec<_>>()
    );
}

#[test]
fn a_path_in_brackets_is_kept_for_the_container_to_refuse_as_in_a_list() {
    assert_eq!(
        read(parse_quote!(#[singleton(deps(a::b))])).0,
        [sibling("a::b")]
    );
}

fn about_the_field(message: &str) -> String {
    format!("field 'exporter': {message}")
}

#[test]
fn a_label_and_a_parent_in_brackets_are_kept_for_the_container_to_check() {
    let meta = DependencyAttrMeta::from_attribute(
        Lifecycle::Singleton,
        &parse_quote!(#[singleton(deps(disk = config, parent(audit)))]),
    )
    .unwrap()
    .settings;
    let deps = read_deps(&DependencyName::new("exporter").unwrap(), meta.deps)
        .unwrap()
        .into_value();
    let disk = Prerequisite {
        field: DependencyName::new("config").unwrap(),
        label: Some(SetterName::new("disk".to_owned()).unwrap()),
    };
    assert_eq!(deps.siblings, [disk]);
    assert_eq!(deps.parents, [DependencyName::new("audit").unwrap()]);
}
