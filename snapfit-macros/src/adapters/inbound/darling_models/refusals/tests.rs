use std::collections::BTreeSet;

use itertools::Itertools;
use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;
use crate::adapters::inbound::darling_models::{
    ContainerAttrMeta, DependencyAttrMeta, FieldDefaultSettingsMeta, OneByOne, Place,
    UnreadableAttribute, read_one_by_one,
};
use crate::domain::Lifecycle;

/// Every refusal of an attribute that does not read.
fn refusals<Settings>(unreadable: UnreadableAttribute<Settings>) -> Vec<Placed<ArgumentProblem>> {
    std::iter::once(unreadable.problem)
        .chain(unreadable.further)
        .collect()
}

/// Every refusal of `tokens`, written in `list`.
fn refused(tokens: TokenStream, list: SettingList) -> Vec<Placed<ArgumentProblem>> {
    match list {
        SettingList::Container => {
            ContainerAttrMeta::from_tokens(tokens).map_or_else(refusals, |read| read.repeated)
        }
        SettingList::Field(lifecycle) => DependencyAttrMeta::from_tokens(lifecycle, tokens)
            .map_or_else(refusals, |read| read.repeated),
        SettingList::FieldDefaults => {
            let OneByOne { refused, .. } =
                read_one_by_one::<FieldDefaultSettingsMeta>(tokens).unwrap();
            refused
        }
    }
}

fn unknown(index: usize, name: &str) -> Placed<ArgumentProblem> {
    Placed::new(
        Place::at(index),
        ArgumentProblem::Unknown(UnknownSetting::new(name, SettingList::Container)),
    )
}

#[rstest]
#[case::beside_a_value_snapfit_refuses_itself(
    quote!(introspection = 3, mode = "async"),
    vec![unknown(1, "mode")]
)]
#[case::two_names_beside_a_quoted_crate(
    quote!(mode = "async", crate = "snapfit", leaf_build = default),
    vec![unknown(0, "mode"), unknown(2, "leaf_build")]
)]
#[case::one_name_twice(quote!(mode = "async", mode), vec![unknown(0, "mode"), unknown(1, "mode")])]
#[case::a_path(quote!(crate::mode = "async"), vec![unknown(0, "crate::mode")])]
fn every_unknown_setting_of_the_container_is_refused_at_itself(
    #[case] settings: TokenStream,
    #[case] expected: Vec<Placed<ArgumentProblem>>,
) {
    assert_eq!(refused(settings, SettingList::Container), expected);
}

#[test]
fn every_literal_is_refused_at_itself() {
    let literal = |index| {
        Placed::new(
            Place::at(index),
            ArgumentProblem::Unreadable("Unexpected meta-item format `literal`".to_owned()),
        )
    };
    assert_eq!(
        refused(quote!("a", crate = di, "a"), SettingList::Container),
        [literal(0), literal(2)]
    );
}

#[rstest]
fn every_setting_a_message_offers_is_one_its_list_reads(
    #[values(
        SettingList::Container,
        SettingList::FieldDefaults,
        SettingList::Field(Lifecycle::Singleton),
        SettingList::Field(Lifecycle::Transient)
    )]
    list: SettingList,
) {
    let offered: TokenStream = offered(list).iter().join(", ").parse().unwrap();

    assert_eq!(refused(offered, list), []);
}

#[test]
fn unknown_settings_that_cannot_be_counted_are_refused_at_the_attribute() {
    let at_the_attribute = |name| {
        Placed::new(
            Place::Attribute,
            ArgumentProblem::Unknown(UnknownSetting::new(name, SettingList::Container)),
        )
    };
    assert_eq!(
        refused(
            quote!(mode = a < b, bogus = c > ::D, mode),
            SettingList::Container
        ),
        [
            at_the_attribute("mode"),
            at_the_attribute("bogus"),
            at_the_attribute("mode")
        ]
    );
}

/// The names darling reads into `Settings`, as its own refusal lists them.
fn read_by_darling<Settings: FromMeta + std::fmt::Debug>() -> BTreeSet<String> {
    let bogus = NestedMeta::parse_meta_list(quote!(bogus)).unwrap();
    let words = Settings::from_list(&bogus).unwrap_err().to_string();
    let (_, names) = words.split_once("Available values: ").unwrap();
    names
        .replace('`', "")
        .split(", ")
        .map(str::to_owned)
        .collect()
}

/// The names a message offers in `list`.
fn offered(list: SettingList) -> BTreeSet<String> {
    let words = UnknownSetting::new("bogus", list).to_string();
    let (_, names) = words.split_once("its settings are ").unwrap();
    names
        .replace(" and ", ", ")
        .split(", ")
        .map(str::to_owned)
        .collect()
}

#[rstest]
#[case::on_the_container(
    read_by_darling::<ContainerAttrMeta>(),
    SettingList::Container,
    &["introspection", "parent"]
)]
#[case::in_field_defaults(
    read_by_darling::<FieldDefaultSettingsMeta>(),
    SettingList::FieldDefaults,
    &[]
)]
#[case::on_a_singleton(
    read_by_darling::<DependencyAttrMeta>(),
    SettingList::Field(Lifecycle::Singleton),
    &[]
)]
#[case::on_a_transient(
    read_by_darling::<DependencyAttrMeta>(),
    SettingList::Field(Lifecycle::Transient),
    &[]
)]
fn every_setting_darling_reads_is_offered_but_the_planned_ones(
    #[case] read: BTreeSet<String>,
    #[case] list: SettingList,
    #[case] planned: &[&str],
) {
    let offered = offered(list);
    let left_out: Vec<_> = read.difference(&offered).collect();
    assert_eq!(left_out, planned);
}
