use quote::quote;

use super::*;
use crate::adapters::inbound::darling_models::written::written_settings;
use crate::adapters::inbound::darling_models::{ContainerAttrMeta, Place};
use crate::domain::{SettingList, UnknownSetting};

fn nested(tokens: proc_macro2::TokenStream) -> Vec<WrittenSetting> {
    written_settings(tokens, SettingList::Container)
        .unwrap()
        .settings
}

/// The container settings `tokens` write, split by whether their name was
/// written before, the settings refused in their shape included.
fn split(tokens: proc_macro2::TokenStream) -> Repeats {
    let written = written_settings(tokens, SettingList::Container).unwrap();
    without_repeats(&written.settings, &written.shapes)
}

fn names(kept: &[WrittenSetting]) -> Vec<String> {
    kept.iter()
        .map(|setting| &setting.value)
        .filter_map(setting_name)
        .collect()
}

fn copy_problems(copy: proc_macro2::TokenStream) -> Vec<ArgumentProblem> {
    let copy = nested(copy).remove(0);
    let refusals = copy_refusals::<ContainerAttrMeta>(&copy, SettingList::Container);
    assert!(refusals.iter().all(|refusal| refusal.place == Place::at(0)));
    refusals.into_iter().map(|refusal| refusal.value).collect()
}

#[test]
fn settings_written_once_are_all_kept() {
    let Repeats {
        kept,
        again: repeated,
        ..
    } = split(quote!(crate = di, parent = Shop));
    assert_eq!(names(&kept), ["crate", "parent"]);
    assert!(repeated.is_empty());
}

#[test]
fn every_setting_after_the_first_of_its_name_is_taken_out() {
    let Repeats {
        kept,
        again: repeated,
        ..
    } = split(quote!(
        crate = di,
        parent = Shop,
        crate,
        crate = 3,
        parent = App
    ));
    assert_eq!(names(&kept), ["crate", "parent"]);
    assert_eq!(names(&repeated), ["crate", "crate", "parent"]);
}

#[test]
fn a_literal_has_no_name_and_is_left_for_darling() {
    let Repeats {
        kept,
        again: repeated,
        ..
    } = split(quote!("a", "a"));
    assert_eq!(kept.len(), 2);
    assert!(repeated.is_empty());
}

#[test]
fn a_setting_is_named_as_darling_spells_its_path() {
    let Repeats {
        again: repeated, ..
    } = split(quote!(a::b, a::b));
    assert_eq!(names(&repeated), ["a::b"]);
}

#[test]
fn a_copy_that_reads_is_refused_as_written_again() {
    assert_eq!(
        copy_problems(quote!(introspection = true)),
        [ArgumentProblem::RepeatedSetting("introspection".to_owned())]
    );
}

/// Settings whose value darling reads, and refuses in its own words.
#[derive(Debug, FromMeta)]
struct DarlingRead {
    #[darling(default)]
    _flag: Option<bool>,
}

#[test]
fn a_copy_whose_value_does_not_read_is_refused_for_its_value_too() {
    let copy = nested(quote!(_flag = 3)).remove(0);
    let problems: Vec<_> = copy_refusals::<DarlingRead>(&copy, SettingList::Container)
        .into_iter()
        .map(|refusal| refusal.value)
        .collect();
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert_eq!(
        problems[0],
        ArgumentProblem::RepeatedSetting("_flag".to_owned())
    );
    assert!(matches!(problems[1], ArgumentProblem::Unreadable(_)));
}

#[test]
fn a_copy_of_a_setting_the_attribute_does_not_know_is_refused_as_unknown_not_as_written_again() {
    assert_eq!(
        copy_problems(quote!(bogus)),
        [ArgumentProblem::Unknown(UnknownSetting::new(
            "bogus",
            SettingList::Container
        ))]
    );
}

fn shape_names(shapes: &[Placed<syn::Path>]) -> Vec<String> {
    shapes
        .iter()
        .map(|shape| path_to_string(&shape.value))
        .collect()
}

#[test]
fn a_setting_that_reads_after_one_refused_in_its_shape_is_kept_and_named_again() {
    let Repeats {
        kept,
        again,
        named_again,
    } = split(quote!(
        crate(snapfit) = snapfit,
        crate = snapfit,
        crate = di
    ));
    assert_eq!(names(&kept), ["crate"]);
    assert_eq!(names(&again), ["crate"]);
    assert_eq!(shape_names(&named_again), ["crate"]);
    assert_eq!(named_again[0].place, Place::at(1));
}

#[rstest::rstest]
#[case::after_one_that_reads(quote!(crate = snapfit, crate(snapfit) = snapfit))]
#[case::after_another_shape(quote!(crate(snapfit) = snapfit, crate[x] = snapfit))]
fn a_setting_refused_in_its_shape_after_one_of_its_name_is_written_again(
    #[case] tokens: proc_macro2::TokenStream,
) {
    let Repeats { named_again, .. } = split(tokens);
    assert_eq!(shape_names(&named_again), ["crate"]);
    assert_eq!(named_again[0].place, Place::at(1));
}

#[test]
fn a_path_is_not_its_first_word_written_again() {
    let Repeats {
        again, named_again, ..
    } = split(quote!(crate[x] = y, crate::x = snapfit));
    assert!(again.is_empty());
    assert!(named_again.is_empty());
}

#[rstest::rstest]
#[case::a_known_setting(quote!(crate(snapfit) = snapfit, crate[x] = y), Some("crate"))]
#[case::an_unknown_setting(quote!(foo[a] = b, foo(c) = d), None)]
fn a_shape_written_again_is_refused_unless_the_list_does_not_know_it(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] refused: Option<&str>,
) {
    let Repeats { named_again, .. } = split(tokens);
    let refusal = named_again_refusal::<ContainerAttrMeta>(&named_again[0]);
    assert_eq!(
        refusal.map(|refusal| refusal.value),
        refused.map(|name| ArgumentProblem::RepeatedSetting(name.to_owned()))
    );
}

#[rstest::rstest]
#[case::shape_first(quote!(async[true] = true, async = true))]
#[case::shape_after(quote!(async = true, async[true] = true))]
fn a_keyword_setting_refused_in_its_shape_is_named_again(#[case] tokens: proc_macro2::TokenStream) {
    let Repeats { named_again, .. } = split(tokens);
    assert_eq!(shape_names(&named_again), ["async"]);
}
