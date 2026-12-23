use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::plain(parse_quote!(disk), "disk")]
#[case::raw(parse_quote!(r#type), "r#type")]
#[case::reserved_in_edition_2024(parse_quote!(gen), "r#gen")]
#[case::written_raw_already(parse_quote!(r#gen), "r#gen")]
fn a_located_name_is_kept_as_written_but_gen_is_made_raw(
    #[case] written: syn::Ident,
    #[case] expected: &str,
) {
    assert_eq!(located_name(&written, written.span()).to_string(), expected);
}
