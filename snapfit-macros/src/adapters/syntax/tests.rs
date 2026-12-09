use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::DispatchAttributeKind;

#[rstest]
#[case::cfg(parse_quote!(#[cfg(test)]))]
#[case::cfg_attr_writing_a_cfg(parse_quote!(#[cfg_attr(all(), cfg(any()))]))]
#[case::nested_cfg_attr(parse_quote!(#[cfg_attr(unix, cfg_attr(test, cfg(feature = "mocks")))]))]
#[case::literal_condition(parse_quote!(#[cfg_attr(true, cfg(false))]))]
#[case::nested_literal_condition(parse_quote!(#[cfg_attr(all(), cfg_attr(true, cfg(false)))]))]
#[case::raw_cfg(parse_quote!(#[r#cfg(test)]))]
#[case::raw_cfg_attr(parse_quote!(#[r#cfg_attr(all(), cfg(any()))]))]
#[case::cfg_attr_writing_a_raw_cfg(parse_quote!(#[cfg_attr(all(), r#cfg(any()))]))]
fn a_cfg_and_a_cfg_attr_that_can_write_one_are_conditional(#[case] attr: syn::Attribute) {
    assert!(is_conditional(&attr));
}

#[rstest]
#[case::doc(parse_quote!(#[cfg_attr(docsrs, doc = "Reads the cfg of the build.")]))]
#[case::lint(parse_quote!(#[cfg_attr(test, allow(dead_code))]))]
fn a_cfg_attr_that_writes_only_other_attributes_is_not_conditional(#[case] attr: syn::Attribute) {
    assert!(!is_conditional(&attr));
}

#[rstest]
#[case::plain(
    parse_quote!(#[cfg_attr(unix, cfg(test), deprecated = "old", cfg_attr(test, cfg(feature = "mocks"), must_use))]),
    parse_quote!(cfg_attr(unix, cfg(test), cfg_attr(test, cfg(feature = "mocks"))))
)]
#[case::raw(
    parse_quote!(#[r#cfg_attr(unix, r#cfg(test), deprecated = "old")]),
    parse_quote!(cfg_attr(unix, r#cfg(test)))
)]
fn a_cfg_attr_keeps_only_the_cfg_it_writes(
    #[case] attr: syn::Attribute,
    #[case] expected: syn::Meta,
) {
    assert_eq!(conditional_part(&attr.meta), Some(expected));
}

#[test]
fn a_cfg_that_a_macro_passes_in_a_group_of_its_own_is_read_through_it() {
    let removed = proc_macro2::Group::new(proc_macro2::Delimiter::None, quote::quote!(cfg(any())));
    let attr: syn::Attribute = parse_quote!(#[cfg_attr(all(), #removed)]);

    assert!(is_conditional(&attr));
}

#[test]
fn a_cfg_attr_whose_condition_is_a_boolean_keeps_only_the_cfg_it_writes() {
    let attr: syn::Attribute = parse_quote!(#[cfg_attr(true, cfg(false), deprecated = "old")]);

    let kept = conditional_part(&attr.meta);

    assert_eq!(kept, Some(parse_quote!(cfg_attr(true, cfg(false)))));
}

#[test]
fn a_cfg_attr_that_cannot_be_read_is_kept_whole() {
    let attr: syn::Attribute = parse_quote!(#[cfg_attr(unix cfg(test))]);

    let kept = conditional_part(&attr.meta);

    assert_eq!(kept, Some(attr.meta));
}

#[rstest]
#[case::singleton(parse_quote!(#[singleton]), Some(FieldAttribute::Singleton))]
#[case::singleton_with_settings(parse_quote!(#[singleton(deps = [db])]), Some(FieldAttribute::Singleton))]
#[case::transient(parse_quote!(#[transient]), Some(FieldAttribute::Transient))]
#[case::old_dispatch(parse_quote!(#[dispatch(Db)]), Some(FieldAttribute::Dispatch))]
#[case::through_a_path(parse_quote!(#[snapfit::singleton]), None)]
#[case::from_the_root(parse_quote!(#[::singleton]), None)]
#[case::capitalised(parse_quote!(#[Singleton]), None)]
#[case::longer_word(parse_quote!(#[singletons]), None)]
#[case::raw_transient(parse_quote!(#[r#transient]), Some(FieldAttribute::Transient))]
#[case::raw_singleton_with_settings(parse_quote!(#[r#singleton(deps = [db])]), Some(FieldAttribute::Singleton))]
#[case::raw_dispatch(parse_quote!(#[r#dispatch(Db)]), Some(FieldAttribute::Dispatch))]
#[case::user_attribute(parse_quote!(#[serde(skip)]), None)]
fn a_field_attribute_is_read_only_when_written_as_its_word_alone(
    #[case] attr: syn::Attribute,
    #[case] expected: Option<FieldAttribute>,
) {
    assert_eq!(attribute_word::<FieldAttribute>(&attr), expected);
    assert_eq!(is_snapfit_attribute(&attr), expected.is_some());
}

#[rstest]
#[case::declaration(
    parse_quote!(#[static_dispatch_for(Database as Db)]),
    Some(DispatchAttributeKind::Declaration)
)]
#[case::extension(
    parse_quote!(#[extend_static_dispatch(Db, [Mock])]),
    Some(DispatchAttributeKind::Extension)
)]
#[case::raw_declaration(
    parse_quote!(#[r#static_dispatch_for(Database as Db)]),
    Some(DispatchAttributeKind::Declaration)
)]
#[case::raw_extension(
    parse_quote!(#[r#extend_static_dispatch(Db, [Mock])]),
    Some(DispatchAttributeKind::Extension)
)]
#[case::through_a_path(parse_quote!(#[snapfit::static_dispatch_for(Database as Db)]), None)]
#[case::the_trait_attribute(parse_quote!(#[static_dispatch]), None)]
#[case::a_field_attribute(parse_quote!(#[singleton]), None)]
fn a_container_attribute_is_a_dispatch_attribute_only_when_written_as_its_word_alone(
    #[case] attr: syn::Attribute,
    #[case] expected: Option<DispatchAttributeKind>,
) {
    assert_eq!(attribute_word::<DispatchAttributeKind>(&attr), expected);
    assert_eq!(is_dispatch_attribute(&attr), expected.is_some());
}

#[rstest]
#[case::plain(parse_quote!(#[container]), true)]
#[case::with_settings(parse_quote!(#[container(leaf_build = default)]), true)]
#[case::raw(parse_quote!(#[r#container]), true)]
#[case::through_a_path(parse_quote!(#[snapfit::container]), false)]
#[case::another_word(parse_quote!(#[containers]), false)]
fn a_container_attribute_is_read_written_plain_or_raw(
    #[case] attr: syn::Attribute,
    #[case] expected: bool,
) {
    assert_eq!(is_container_attribute(&attr), expected);
}

#[rstest]
#[case::plain(parse_quote!(#[static_dispatch]), true)]
#[case::through_a_path(parse_quote!(#[snapfit::static_dispatch]), true)]
#[case::raw(parse_quote!(#[r#static_dispatch]), true)]
#[case::raw_through_a_path(parse_quote!(#[snapfit::r#static_dispatch]), true)]
#[case::the_container_attribute(parse_quote!(#[static_dispatch_for(Database as Db)]), false)]
fn a_static_dispatch_attribute_is_read_written_plain_or_raw(
    #[case] attr: syn::Attribute,
    #[case] expected: bool,
) {
    assert_eq!(is_static_dispatch_attribute(&attr), expected);
}

#[rstest]
#[case::plain(parse_quote!(remote), true)]
#[case::raw(parse_quote!(r#remote), true)]
#[case::another_word(parse_quote!(remotes), false)]
#[case::raw_keyword(parse_quote!(r#type), false)]
fn an_identifier_is_a_word_written_plain_or_raw(#[case] ident: syn::Ident, #[case] expected: bool) {
    assert_eq!(is_word(&ident, "remote"), expected);
}
