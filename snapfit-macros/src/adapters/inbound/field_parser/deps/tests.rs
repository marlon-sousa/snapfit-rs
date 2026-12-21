use quote::{format_ident, quote};
use rstest::rstest;
use syn::parse_quote;

use super::super::super::darling_models::DependencyAttrMeta;
use super::*;
use crate::domain::Lifecycle;
use crate::domain::{SettingPlace, SettingPosition};
use crate::test_support::{labelled, message_and_place, through_a_macro};

fn deps(attr: syn::Attribute) -> Deps {
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr)
        .unwrap()
        .settings;
    read_deps(&DependencyName::new("exporter").unwrap(), meta.deps)
        .unwrap()
        .finish()
        .unwrap()
}

#[test]
fn a_label_names_the_setter_its_field_is_passed_to() {
    let deps = deps(parse_quote!(
        #[singleton(deps = [disk = folder_files, config, parent(audit)])]
    ));
    let config = Prerequisite::new(DependencyName::new("config").unwrap());

    assert_eq!(deps.siblings, [labelled("folder_files", "disk"), config]);
    assert_eq!(deps.parents, [DependencyName::new("audit").unwrap()]);
    assert_eq!(
        deps.setters,
        [format_ident!("disk"), format_ident!("config")]
    );
}

#[test]
fn a_quoted_sibling_is_passed_to_the_setter_of_its_name() {
    let deps = deps(parse_quote!(#[singleton(deps = ["config"])]));

    assert_eq!(deps.setters, [format_ident!("config")]);
}

/// The messages of every problem the field's `deps` has.
fn errors(attr: syn::Attribute) -> Vec<String> {
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr)
        .unwrap()
        .settings;
    Accepted::problems(read_deps(
        &DependencyName::new("exporter").unwrap(),
        meta.deps,
    ))
    .iter()
    .map(ToString::to_string)
    .collect()
}

#[test]
fn every_bad_entry_is_reported_in_the_order_written() {
    assert_eq!(
        errors(parse_quote!(
            #[singleton(deps = ["", config + 1, config, a::b = config, parent()])]
        )),
        [
            "field 'exporter': a name in the attribute cannot be blank",
            "field 'exporter': the deps entry 'config + 1' is not the name of a field; write another field's name, such as config",
            "field 'exporter': the deps entry 'a::b = config' is not a label; write the setter, then '=', then the field, each a single name, such as disk = folder_files",
            "field 'exporter': the deps entry 'parent()' names no single dependency; parent(...) is planned for a future version of snapfit and is not implemented yet",
        ]
    );
}

#[test]
fn deps_that_is_not_a_list_says_to_write_one() {
    let not_a_list =
        "is not a list of fields; write the fields in square brackets, such as deps = [config]";

    assert_eq!(
        errors(parse_quote!(#[singleton(deps = config)])),
        [format!("field 'exporter': 'deps = config' {not_a_list}")]
    );
    assert_eq!(
        errors(parse_quote!(#[singleton(deps)])),
        [format!("field 'exporter': 'deps' {not_a_list}")]
    );
}

#[rstest]
#[case::fields(
    parse_quote!(#[singleton(deps(config, disk = folder_files))]),
    "config, disk = folder_files"
)]
#[case::empty(parse_quote!(#[singleton(deps())]), "")]
fn deps_in_parentheses_says_to_write_the_same_entries_in_square_brackets(
    #[case] attr: syn::Attribute,
    #[case] entries: &str,
) {
    assert_eq!(
        errors(attr),
        [format!(
            "field 'exporter': 'deps({entries})' writes its fields in parentheses; write them in square brackets: deps = [{entries}]"
        )]
    );
}

#[rstest]
#[case::in_square_brackets(
    parse_quote!(#[singleton(deps[config, disk = folder_files])]),
    "field 'exporter': 'deps[config, disk = folder_files]' leaves out the equals sign before its square brackets; write deps = [config, disk = folder_files]"
)]
#[case::in_braces(
    parse_quote!(#[singleton(deps{config})]),
    "field 'exporter': 'deps{config}' writes its fields in braces; write them in square brackets: deps = [config]"
)]
#[case::empty_square_brackets(
    parse_quote!(#[singleton(deps[])]),
    "field 'exporter': 'deps[]' leaves out the equals sign before its square brackets; write deps = []"
)]
#[case::in_braces_through_a_macro(
    {
        let meta = through_a_macro(quote!(deps{config}));
        parse_quote!(#[singleton(#meta)])
    },
    "field 'exporter': 'deps{config}' writes its fields in braces; write them in square brackets: deps = [config]"
)]
fn deps_in_other_brackets_names_the_brackets_written(
    #[case] attr: syn::Attribute,
    #[case] expected: &str,
) {
    assert_eq!(errors(attr), [expected]);
}

#[test]
fn deps_repeated_in_other_brackets_is_refused_at_the_copy_beside_each_copy_s_brackets() {
    let field: syn::Field =
        parse_quote!(#[singleton(deps[config], deps{config})] exporter: Exporter);

    let refusals: Vec<_> = Accepted::problems(super::super::parse_field(&field))
        .iter()
        .map(message_and_place)
        .collect();

    let copy = Some(SettingPlace::Field(SettingPosition::new(1)));
    assert_eq!(
        refusals,
        [
            (
                "field 'exporter': 'deps[config]' leaves out the equals sign before its square brackets; write deps = [config]".to_owned(),
                None
            ),
            (
                "field 'exporter': the setting 'deps' is written more than once; keep one".to_owned(),
                copy
            ),
            (
                "field 'exporter': 'deps{config}' writes its fields in braces; write them in square brackets: deps = [config]".to_owned(),
                copy
            ),
        ]
    );
}

mod one_list;
mod read_within;
mod untaken;
