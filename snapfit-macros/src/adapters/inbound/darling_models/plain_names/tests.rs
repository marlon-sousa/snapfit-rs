use quote::ToTokens;
use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::path(parse_quote!(r#async), parse_quote!(async))]
#[case::list(parse_quote!(r#deps(config)), parse_quote!(deps(config)))]
#[case::name_value(parse_quote!(r#build = r#default), parse_quote!(build = r#default))]
#[case::several_segments(parse_quote!(r#a::r#b = c), parse_quote!(a::b = c))]
#[case::plain(parse_quote!(build = default), parse_quote!(build = default))]
#[case::literal(parse_quote!("r#build"), parse_quote!("r#build"))]
fn a_setting_is_named_by_its_plain_word_and_keeps_its_value(
    #[case] written: NestedMeta,
    #[case] expected: NestedMeta,
) {
    assert_eq!(
        plain_named(written).to_token_stream().to_string(),
        expected.to_token_stream().to_string()
    );
}
