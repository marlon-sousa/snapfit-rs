//! Tests: the container's attribute reads each setting it knows.

use quote::quote;

use super::super::*;
use crate::domain::Introspection;

#[test]
fn the_container_attribute_reads_every_setting() {
    let meta = ContainerAttrMeta::from_tokens(quote!(
        parent = AppContainer,
        introspection = true,
        concurrent_build = true,
        field_defaults(async = true),
        crate = di
    ))
    .unwrap()
    .settings;

    assert_eq!(
        meta.parent,
        Some(Enclosable::Value(ParentTypeMeta::Named(
            "AppContainer".to_string()
        )))
    );
    assert_eq!(
        meta.introspection,
        Some(Enclosable::Value(IntrospectionMeta::Written(
            Introspection::On
        )))
    );
    assert_eq!(
        meta.concurrent_build,
        Some(BooleanMeta::True(quote::format_ident!("concurrent_build")))
    );
    assert!(matches!(
        meta.field_defaults,
        Some(FieldDefaultsMeta::List(_))
    ));
    assert_eq!(
        meta.runtime,
        Some(Enclosable::Value(RuntimeMeta::Path(syn::parse_quote!(di))))
    );
}

#[test]
fn the_container_attribute_reads_a_quoted_parent_and_no_settings() {
    let empty = ContainerAttrMeta::from_tokens(quote!()).unwrap().settings;
    assert_eq!(empty, ContainerAttrMeta::default());

    let meta = ContainerAttrMeta::from_tokens(quote!(parent = "ParentScope"))
        .unwrap()
        .settings;
    assert_eq!(
        meta.parent,
        Some(Enclosable::Value(ParentTypeMeta::Named(
            "ParentScope".to_string()
        )))
    );
}
