use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::plain(parse_quote!(remote), true)]
#[case::raw(parse_quote!(r#remote), true)]
#[case::another_word(parse_quote!(remotes), false)]
fn an_identifier_is_a_word_written_plain_or_raw(#[case] ident: syn::Ident, #[case] expected: bool) {
    assert_eq!(is_word(&ident, "remote"), expected);
}
