//! Tests: setting names and words written as raw identifiers are read as
//! the plain words, as rustc reads them.

use quote::quote;
use syn::parse_quote;

use super::super::*;
use crate::domain::Lifecycle;

#[test]
fn a_dependency_attribute_reads_raw_setting_names_and_a_raw_parent_as_the_plain_words() {
    let attr: syn::Attribute = parse_quote!(
        #[singleton(r#deps = [r#parent(db), session], r#async = true, r#build = r#factory)]
    );
    let meta = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr)
        .unwrap()
        .settings;

    assert_eq!(
        meta.deps.0,
        vec![
            Ok(PrerequisiteMeta::Parent("db".into())),
            super::sibling("session")
        ]
    );
    assert_eq!(
        meta.is_async,
        Some(BooleanMeta::True(quote::format_ident!("async")))
    );
    assert!(matches!(
        meta.build,
        Some(BuildMeta::Word {
            word: BuildWord::Factory,
            ..
        })
    ));
}

#[test]
fn the_container_attribute_reads_raw_setting_names_as_the_plain_words() {
    let meta = ContainerAttrMeta::from_tokens(quote!(
        r#field_defaults(leaf_build = default),
        r#concurrent_build = true
    ))
    .unwrap()
    .settings;

    assert!(matches!(
        meta.field_defaults,
        Some(FieldDefaultsMeta::List(_))
    ));
    assert!(matches!(meta.concurrent_build, Some(BooleanMeta::True(_))));
}

#[test]
fn the_settings_of_field_defaults_read_raw_names_as_the_plain_words() {
    let OneByOne { read, refused, .. } = read_one_by_one::<FieldDefaultSettingsMeta>(quote!(
        r#leaf_build = r#default,
        r#async = true,
        r#fallible = false
    ))
    .unwrap();

    assert!(refused.is_empty());
    let [leaf_build, asynchrony, fallibility] = read.as_slice() else {
        panic!("three settings read: {read:?}");
    };
    assert!(matches!(
        leaf_build.value.leaf_build,
        Some(BuildMeta::Word {
            word: BuildWord::Default,
            ..
        })
    ));
    assert!(matches!(
        asynchrony.value.is_async,
        Some(BooleanMeta::True(_))
    ));
    assert_eq!(fallibility.value.fallible, Some(BooleanMeta::False));
}

#[test]
fn a_setting_written_raw_and_plain_is_written_twice() {
    let attr: syn::Attribute = parse_quote!(#[singleton(deps = [], r#deps = [])]);

    let read = DependencyAttrMeta::from_attribute(Lifecycle::Singleton, &attr).unwrap();

    let [repeated] = read.repeated.as_slice() else {
        panic!("one refusal: {:?}", read.repeated);
    };
    assert_eq!(
        repeated.value.to_string(),
        "the setting 'deps' is written more than once; keep one"
    );
}
