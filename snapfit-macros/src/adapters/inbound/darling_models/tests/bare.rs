//! Tests: a setting written with no value is read, for snapfit to refuse in
//! its own words.

use quote::quote;
use syn::parse_quote;

use super::super::*;
use crate::domain::Lifecycle;

#[test]
fn every_container_setting_that_takes_a_value_is_read_bare() {
    let meta =
        ContainerAttrMeta::from_tokens(quote!(parent, concurrent_build, field_defaults, crate))
            .unwrap()
            .settings;

    assert_eq!(meta.parent, Some(Enclosable::Value(ParentTypeMeta::Bare)));
    assert_eq!(meta.concurrent_build, Some(BooleanMeta::Bare));
    assert_eq!(meta.field_defaults, Some(FieldDefaultsMeta::Bare));
    assert_eq!(meta.runtime, Some(Enclosable::Value(RuntimeMeta::Bare)));
}

#[test]
fn a_bare_build_on_a_field_is_read_bare() {
    let attr: syn::Attribute = parse_quote!(#[singleton(build)]);
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr)
        .unwrap()
        .settings;

    assert_eq!(meta.build, Some(BuildMeta::Bare));
}
