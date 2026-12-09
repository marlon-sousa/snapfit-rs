//! Tests: setting names and words written as raw identifiers are read as
//! the plain words, as rustc reads them.

use quote::quote;
use syn::parse_quote;

use super::super::*;

#[test]
fn a_dependency_attribute_reads_raw_setting_names_and_a_raw_parent_as_the_plain_words() {
    let attr: syn::Attribute = parse_quote!(
        #[singleton(r#deps = [r#parent(db), session], r#async, r#build = r#factory)]
    );
    let meta = DependencyAttrMeta::from_attribute(&attr).unwrap();

    assert_eq!(
        meta.deps.0,
        vec![
            Ok(PrerequisiteMeta::Parent("db".into())),
            super::sibling("session")
        ]
    );
    assert!(meta.is_async);
    assert!(matches!(
        meta.build,
        Some(BuildMeta::Word {
            word: BuildWord::Factory,
            ..
        })
    ));
}

#[test]
fn the_container_attribute_reads_a_raw_setting_name_as_the_plain_word() {
    let meta = ContainerAttrMeta::from_tokens(quote!(r#leaf_build = default)).unwrap();

    assert!(matches!(
        meta.leaf_build,
        Some(BuildMeta::Word {
            word: BuildWord::Default,
            ..
        })
    ));
}

#[test]
fn a_setting_written_raw_and_plain_is_written_twice() {
    let attr: syn::Attribute = parse_quote!(#[singleton(deps = [], r#deps = [])]);

    let refused = DependencyAttrMeta::from_attribute(&attr).unwrap_err();

    assert!(refused.repeated.is_empty());
    assert_eq!(
        refused.problem.value.to_string(),
        "the setting 'deps' is written more than once; keep one"
    );
}
