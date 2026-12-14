use quote::quote;

use super::super::FieldDefaultSettingsMeta;
use super::super::unreadable_attribute::{Place, Placed};
use super::*;

fn places<T>(found: &[Placed<T>]) -> Vec<Place> {
    found.iter().map(|placed| placed.place).collect()
}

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
