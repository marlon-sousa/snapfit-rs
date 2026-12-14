//! Tests: what an attribute that does not read still reports.

use quote::{format_ident, quote};
use syn::parse_quote;

use super::super::*;
use crate::adapters::inbound::test_support::places;
use crate::domain::Enclosure;
use crate::domain::Introspection;
use crate::domain::Lifecycle;

fn placed<T>(place: Place, value: T) -> Placed<T> {
    Placed::new(place, value)
}

#[test]
fn each_setting_that_reads_alone_is_kept_when_another_does_not_read() {
    let attr: syn::Attribute = parse_quote!(#[singleton(
        deps = [config + 1],
        bogus,
        build = frobnicate,
        fallible = maybe,
        deps = [a::b = config]
    )]);
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap_err();

    assert!(matches!(
        unreadable.problem.value,
        ArgumentProblem::Unreadable(_)
    ));
    assert_eq!(unreadable.problem.place, Place::Attribute);
    let places = places(&unreadable.settings);
    assert_eq!(
        places,
        [Place::at(0), Place::at(2), Place::at(3), Place::at(4)]
    );
    let kept: Vec<DependencyAttrMeta> = unreadable
        .settings
        .into_iter()
        .map(|kept| kept.value)
        .collect();
    assert_eq!(
        kept[0].deps.0,
        [Err(ArgumentProblem::NotAField("config + 1".to_string()))]
    );
    assert_eq!(
        kept[1].build,
        Some(BuildMeta::UnknownWord(format_ident!("frobnicate")))
    );
    assert_eq!(
        kept[2].fallible,
        Some(BooleanMeta::NotABoolean("maybe".to_string()))
    );
    assert_eq!(
        kept[3].deps.0,
        [Err(ArgumentProblem::NotALabel("a::b = config".to_string()))]
    );
}

#[test]
fn a_setting_that_does_not_read_alone_is_left_to_darlings_problem() {
    let attr: syn::Attribute = parse_quote!(#[singleton(build(default), fallible(true), bogus)]);
    let unreadable = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap_err();

    assert_eq!(
        unreadable.settings,
        [
            placed(
                Place::at(0),
                DependencyAttrMeta {
                    build: Some(BuildMeta::Enclosed {
                        enclosure: Enclosure::Parentheses,
                        inside: Some(Box::new(BuildMeta::Word {
                            word: BuildWord::Default,
                            written: format_ident!("default"),
                        })),
                    }),
                    ..DependencyAttrMeta::default()
                }
            ),
            placed(
                Place::at(1),
                DependencyAttrMeta {
                    fallible: Some(BooleanMeta::Enclosed(Enclosure::Parentheses)),
                    ..DependencyAttrMeta::default()
                }
            )
        ]
    );
}

#[test]
fn each_container_setting_that_reads_alone_is_kept_when_another_does_not_read() {
    let unreadable = ContainerAttrMeta::from_tokens(quote!(
        concurrent_build = maybe,
        bogus,
        parent = AppContainer
    ))
    .unwrap_err();

    assert!(matches!(
        unreadable.problem.value,
        ArgumentProblem::Unreadable(_)
    ));
    assert_eq!(
        unreadable.settings,
        [
            placed(
                Place::at(0),
                ContainerAttrMeta {
                    concurrent_build: Some(BooleanMeta::NotABoolean("maybe".to_string())),
                    ..ContainerAttrMeta::default()
                }
            ),
            placed(
                Place::at(2),
                ContainerAttrMeta {
                    parent: Some(Enclosable::Value(ParentTypeMeta::Named(
                        "AppContainer".to_string()
                    ))),
                    ..ContainerAttrMeta::default()
                }
            ),
        ]
    );
}

#[test]
fn a_setting_written_again_is_refused_beside_the_first_of_each_name_read_together() {
    let read =
        ContainerAttrMeta::from_tokens(quote!(parent = Shop, parent = App, crate = di, crate))
            .unwrap();

    assert_eq!(
        read.settings.parent,
        Some(Enclosable::Value(ParentTypeMeta::Named("Shop".to_string())))
    );
    assert_eq!(
        read.repeated,
        [
            placed(
                Place::at(1),
                ArgumentProblem::RepeatedSetting("parent".to_string())
            ),
            placed(
                Place::at(3),
                ArgumentProblem::RepeatedSetting("crate".to_string())
            ),
        ]
    );
    let places = places(&read.copies);
    assert_eq!(places, [Place::at(1), Place::at(3)]);
    assert_eq!(
        read.copies[0].value.parent,
        Some(Enclosable::Value(ParentTypeMeta::Named("App".to_string())))
    );
    assert_eq!(
        read.copies[1].value.runtime,
        Some(Enclosable::Value(RuntimeMeta::Bare))
    );
}

#[test]
fn a_setting_written_again_is_refused_beside_darlings_problem() {
    let unreadable =
        ContainerAttrMeta::from_tokens(quote!(bogus, introspection = true, introspection = 3))
            .unwrap_err();

    assert!(matches!(
        unreadable.problem.value,
        ArgumentProblem::Unreadable(_)
    ));
    assert_eq!(
        unreadable.further,
        [placed(
            Place::at(2),
            ArgumentProblem::RepeatedSetting("introspection".to_string())
        )]
    );
    assert_eq!(
        unreadable.settings,
        [
            placed(
                Place::at(1),
                ContainerAttrMeta {
                    introspection: Some(Enclosable::Value(IntrospectionMeta::Written(
                        Introspection::On
                    ))),
                    ..ContainerAttrMeta::default()
                }
            ),
            placed(
                Place::at(2),
                ContainerAttrMeta {
                    introspection: Some(Enclosable::Value(IntrospectionMeta::NotABoolean(
                        "3".to_owned()
                    ))),
                    ..ContainerAttrMeta::default()
                }
            )
        ]
    );
}
