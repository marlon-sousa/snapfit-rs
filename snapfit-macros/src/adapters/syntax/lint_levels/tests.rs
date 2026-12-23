use quote::ToTokens;
use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::an_allow_as_written(parse_quote!(#[allow(dead_code, reason = "kept")]), vec!["allow (dead_code , reason = \"kept\")"])]
#[case::an_expect_as_an_allow(parse_quote!(#[expect(deprecated)]), vec!["allow (deprecated)"])]
#[case::a_deprecated_word(parse_quote!(#[deprecated]), vec!["allow (deprecated)"])]
#[case::a_deprecated_note(parse_quote!(#[deprecated = "use name"]), vec!["allow (deprecated)"])]
#[case::a_deprecated_list(parse_quote!(#[deprecated(since = "1.0", note = "use name")]), vec!["allow (deprecated)"])]
#[case::a_raw_deprecated(parse_quote!(#[r#deprecated]), vec!["allow (deprecated)"])]
#[case::a_raw_allow(parse_quote!(#[r#allow(unused)]), vec!["r#allow (unused)"])]
#[case::under_a_cfg_attr(parse_quote!(#[cfg_attr(test, deprecated)]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::under_a_cfg_attr_that_is_off(parse_quote!(#[cfg_attr(any(), deprecated = "off")]), vec!["cfg_attr (any () , allow (deprecated))"])]
#[case::under_a_raw_cfg_attr(parse_quote!(#[r#cfg_attr(test, deprecated)]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::under_a_cfg_attr_with_a_literal_condition(parse_quote!(#[cfg_attr(true, deprecated)]), vec!["cfg_attr (true , allow (deprecated))"])]
#[case::only_the_lint_levels_of_a_cfg_attr(parse_quote!(#[cfg_attr(test, doc = "x", deprecated, inline)]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::under_nested_cfg_attrs(parse_quote!(#[cfg_attr(test, cfg_attr(unix, deprecated))]), vec!["cfg_attr (test , cfg_attr (unix , allow (deprecated)))"])]
#[case::not_a_cfg_attr_writing_none(parse_quote!(#[cfg_attr(test, doc = "x")]), vec![])]
#[case::not_another_attribute(parse_quote!(#[inline]), vec![])]
#[case::not_a_warn(parse_quote!(#[warn(deprecated)]), vec![])]
#[case::not_an_allow_that_is_no_list(parse_quote!(#[allow]), vec![])]
#[case::not_a_path(parse_quote!(#[lints::deprecated]), vec![])]
fn a_copy_keeps_the_allows_and_deprecations_of_its_item(
    #[case] attr: syn::Attribute,
    #[case] expected: Vec<&str>,
) {
    let kept: Vec<_> = kept_allows(&[attr])
        .iter()
        .map(|meta| meta.to_token_stream().to_string())
        .collect();
    assert_eq!(kept, expected);
}

#[rstest]
#[case::a_deprecated_note(parse_quote!(#[deprecated = "use Store"]), vec!["allow (deprecated)"])]
#[case::a_deprecated_list(parse_quote!(#[deprecated(since = "0.1.0", note = "use Store")]), vec!["allow (deprecated)"])]
#[case::a_raw_deprecated(parse_quote!(#[r#deprecated]), vec!["allow (deprecated)"])]
#[case::under_a_cfg_attr(parse_quote!(#[cfg_attr(test, deprecated)]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::only_the_deprecation_of_a_cfg_attr(parse_quote!(#[cfg_attr(test, allow(unused), deprecated)]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::not_an_allow(parse_quote!(#[allow(dead_code)]), vec![])]
#[case::not_an_expect(parse_quote!(#[expect(unused)]), vec![])]
#[case::not_a_cfg_attr_writing_only_an_allow(parse_quote!(#[cfg_attr(test, allow(unused))]), vec![])]
fn a_copy_of_a_deprecated_item_allows_deprecated_alone(
    #[case] attr: syn::Attribute,
    #[case] expected: Vec<&str>,
) {
    let kept: Vec<_> = deprecation_allows(&[attr])
        .iter()
        .map(|meta| meta.to_token_stream().to_string())
        .collect();
    assert_eq!(kept, expected);
}

#[rstest]
#[case::an_allow_as_written(parse_quote!(#[allow(deprecated, reason = "kept")]), vec!["allow (deprecated , reason = \"kept\")"])]
#[case::a_raw_allow(parse_quote!(#[r#allow(deprecated)]), vec!["r#allow (deprecated)"])]
#[case::an_expect_as_an_allow(parse_quote!(#[expect(deprecated)]), vec!["allow (deprecated)"])]
#[case::not_an_allow_that_is_no_list(parse_quote!(#[allow]), vec![])]
#[case::not_an_allow_after_equals(parse_quote!(#[allow = "deprecated"]), vec![])]
#[case::not_a_warn(parse_quote!(#[warn(deprecated)]), vec![])]
#[case::not_a_deny(parse_quote!(#[deny(deprecated)]), vec![])]
#[case::not_a_forbid(parse_quote!(#[forbid(deprecated)]), vec![])]
#[case::under_a_cfg_attr(parse_quote!(#[cfg_attr(test, allow(deprecated), deprecated, deny(unused))]), vec!["cfg_attr (test , allow (deprecated))"])]
#[case::not_a_deprecated(parse_quote!(#[deprecated = "use Store"]), vec![])]
#[case::not_a_cfg_attr_writing_only_a_deprecated(parse_quote!(#[cfg_attr(test, deprecated)]), vec![])]
#[case::not_another_attribute(parse_quote!(#[inline]), vec![])]
fn what_is_written_from_an_item_keeps_the_allows_the_user_writes_alone(
    #[case] attr: syn::Attribute,
    #[case] expected: Vec<&str>,
) {
    let kept: Vec<_> = written_allows(&[attr])
        .iter()
        .map(|meta| meta.to_token_stream().to_string())
        .collect();
    assert_eq!(kept, expected);
}

#[rstest]
#[case::a_word(parse_quote!(#[deprecated]), true)]
#[case::a_note(parse_quote!(#[deprecated = "use Store"]), true)]
#[case::a_list(parse_quote!(#[deprecated(since = "0.1.0", note = "use Store")]), true)]
#[case::raw(parse_quote!(#[r#deprecated]), true)]
#[case::not_an_allow(parse_quote!(#[allow(deprecated)]), false)]
#[case::not_a_doc(parse_quote!(#[doc = "deprecated"]), false)]
#[case::not_a_path(parse_quote!(#[lints::deprecated]), false)]
fn a_getter_carries_the_deprecated_attribute_alone(
    #[case] attr: syn::Attribute,
    #[case] carried: bool,
) {
    assert_eq!(is_deprecated(&attr), carried);
}
