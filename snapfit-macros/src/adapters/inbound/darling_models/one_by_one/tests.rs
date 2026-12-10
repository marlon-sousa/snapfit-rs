use quote::quote;

use super::super::FieldDefaultSettingsMeta;
use super::super::unreadable_attribute::Place;
use super::*;

#[test]
fn each_setting_that_reads_is_kept_at_its_place_copies_included() {
    let OneByOne { read, refused } =
        read_one_by_one::<FieldDefaultSettingsMeta>(quote!(async = true, bogus, async = false))
            .unwrap();

    let places: Vec<_> = read.iter().map(|setting| setting.place).collect();
    assert_eq!(places, [Place::at(0), Place::at(2)]);
    let refused: Vec<_> = refused.iter().map(|refusal| refusal.place).collect();
    assert_eq!(refused, [Place::at(1), Place::at(2)]);
}

#[test]
fn no_settings_read_as_none() {
    let OneByOne { read, refused } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!()).unwrap();

    assert!(read.is_empty());
    assert!(refused.is_empty());
}

#[test]
fn settings_that_do_not_read_as_a_list_are_refused_as_a_whole() {
    assert!(read_one_by_one::<FieldDefaultSettingsMeta>(quote!(= = =)).is_err());
}
