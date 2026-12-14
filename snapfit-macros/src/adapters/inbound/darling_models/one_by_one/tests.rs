use quote::quote;

use super::super::FieldDefaultSettingsMeta;
use super::super::unreadable_attribute::Place;
use super::*;
use crate::adapters::inbound::test_support::places;

#[test]
fn each_setting_is_kept_at_its_place_and_each_copy_apart() {
    let OneByOne {
        read,
        refused,
        copies,
        repeated,
    } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!(async = true, bogus, async = false))
        .unwrap();

    assert_eq!(places(&read), [Place::at(0)]);
    assert_eq!(places(&refused), [Place::at(1)]);
    assert_eq!(places(&copies), [Place::at(2)]);
    assert_eq!(places(&repeated), [Place::at(2)]);
}

#[test]
fn a_leaf_build_in_brackets_written_twice_is_repeated_and_each_copy_still_read() {
    let OneByOne {
        read,
        refused,
        copies,
        repeated,
    } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!(
        leaf_build(default),
        leaf_build(default)
    ))
    .unwrap();

    assert_eq!(places(&read), [Place::at(0)]);
    assert!(refused.is_empty());
    assert_eq!(places(&copies), [Place::at(1)]);
    assert_eq!(places(&repeated), [Place::at(1)]);
}

#[test]
fn no_settings_read_as_none() {
    let OneByOne {
        read,
        refused,
        copies,
        repeated,
    } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!()).unwrap();

    assert!(read.is_empty() && refused.is_empty() && copies.is_empty() && repeated.is_empty());
}

#[test]
fn settings_that_do_not_read_as_a_list_are_refused_as_a_whole() {
    assert!(read_one_by_one::<FieldDefaultSettingsMeta>(quote!(= = =)).is_err());
}

#[test]
fn a_setting_syn_cannot_read_is_refused_at_it_beside_the_settings_that_read() {
    let OneByOne { read, refused, .. } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!(
        async[true] = true,
        fallible = maybe
    ))
    .unwrap();

    assert_eq!(places(&read), [Place::at(1)]);
    let [first] = refused.as_slice() else {
        panic!("one refusal");
    };
    assert_eq!(first.place, Place::at(0));
    assert_eq!(
        first.value.to_string(),
        "'async[true] = true' writes its value both in square brackets and after an equals sign; write it once, after the equals sign"
    );
}
