//! Tests: an attribute with a setting syn cannot read, in a shape snapfit names.

use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::*;
use crate::adapters::inbound::test_support::places;
use crate::domain::{Lifecycle, ShapeProblem};

#[rstest]
#[case::a_build_in_braces(parse_quote!(#[singleton(build = builder{start = open}, async = maybe)]))]
#[case::brackets_then_nothing(parse_quote!(#[singleton(deps[a] =, async = maybe)]))]
fn a_setting_beside_one_syn_cannot_read_is_read_alone_at_its_place(#[case] attr: syn::Attribute) {
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap_err();

    assert_eq!(unreadable.problem.place, Place::at(0));
    assert!(matches!(
        &unreadable.problem.value,
        ArgumentProblem::Shape(shape) if matches!(
            **shape,
            ShapeProblem::BuildInBraces { .. } | ShapeProblem::EnclosedBeforeNothing { .. }
        )
    ));
    assert!(unreadable.further.is_empty());
    assert_eq!(
        unreadable.settings,
        [Placed::new(
            Place::at(1),
            DependencyAttrMeta {
                is_async: Some(BooleanMeta::NotABoolean("maybe".to_string())),
                ..DependencyAttrMeta::default()
            }
        )]
    );
}

#[test]
fn each_copy_of_a_setting_beside_one_syn_cannot_read_points_at_itself() {
    let attr: syn::Attribute =
        parse_quote!(#[transient(context[Config] = Config, async = maybe, async = maybe)]);
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Transient, &attr).unwrap_err();

    let places = places(&unreadable.settings);
    assert_eq!(places, [Place::at(1), Place::at(2)]);
}

#[test]
fn a_typed_setting_beside_one_syn_cannot_read_is_still_read() {
    let attr: syn::Attribute = parse_quote!(#[singleton(context[A] = B, implementation = 3)]);
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap_err();

    assert!(matches!(
        unreadable.settings.as_slice(),
        [Placed { place: Place::Attribute, value }] if !value.implementations.is_empty()
    ));
}

#[test]
fn a_build_in_braces_written_twice_is_refused_at_each_copy_and_its_copy_as_written_again() {
    let attr: syn::Attribute = parse_quote!(#[singleton(
        build = builder{start = open},
        build = builder{start = open}
    )]);
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap_err();

    let places: Vec<Place> = std::iter::once(&unreadable.problem)
        .chain(&unreadable.further)
        .map(|refused| refused.place)
        .collect();
    assert_eq!(places, [Place::at(0), Place::at(1), Place::at(1)]);
    assert_eq!(
        unreadable.further[1].value,
        ArgumentProblem::RepeatedSetting("build".to_owned())
    );
}

fn repeated(place: Place, setting: &str) -> Vec<Placed<ArgumentProblem>> {
    vec![Placed::new(
        place,
        ArgumentProblem::RepeatedSetting(setting.to_owned()),
    )]
}

#[test]
fn a_crate_in_brackets_beside_a_crate_after_an_equals_sign_is_read_and_repeated() {
    let read = ContainerAttrMeta::from_tokens(quote!(crate(snapfit), crate = snapfit)).unwrap();

    assert!(matches!(
        read.settings.runtime,
        Some(Enclosable::Enclosed { .. })
    ));
    assert_eq!(read.repeated, repeated(Place::at(1), "crate"));
}

#[test]
fn a_build_in_brackets_written_twice_is_repeated_and_each_copy_is_still_read() {
    let attr: syn::Attribute = parse_quote!(#[singleton(build(default), build(factory))]);
    let read = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap();

    assert_eq!(read.repeated, repeated(Place::at(1), "build"));
    assert!(is_enclosed(read.settings.build.as_ref()));
    let [copy] = read.copies.as_slice() else {
        panic!("one copy");
    };
    assert_eq!(copy.place, Place::at(1));
    assert!(is_enclosed(copy.value.build.as_ref()));
}

fn is_enclosed(build: Option<&BuildMeta>) -> bool {
    matches!(build, Some(BuildMeta::Enclosed { .. }))
}

#[test]
fn a_crate_in_brackets_written_twice_is_repeated_and_each_copy_is_still_read() {
    let read = ContainerAttrMeta::from_tokens(quote!(crate(snapfit), crate(snapfit))).unwrap();

    assert_eq!(read.repeated, repeated(Place::at(1), "crate"));
    let copies: Vec<Place> = read
        .copies
        .iter()
        .filter(|copy| matches!(copy.value.runtime, Some(Enclosable::Enclosed { .. })))
        .map(|copy| copy.place)
        .collect();
    assert_eq!(copies, [Place::at(1)]);
    assert!(matches!(
        read.settings.runtime,
        Some(Enclosable::Enclosed { .. })
    ));
}
