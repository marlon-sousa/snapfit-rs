use rstest::rstest;
use syn::parse_quote;

use super::*;

// Where each token points is pinned by the scenarios of a fallible field
// whose constructor returns a plain value, which rustc reports once only
// when every token of the path is at the field's fallible word.
#[rstest]
#[case::snapfit(parse_quote!(::snapfit))]
#[case::from_the_crate(parse_quote!(crate::di))]
#[case::absolute(parse_quote!(::shop::di))]
fn the_runtime_path_keeps_its_text_whatever_its_span(#[case] runtime: syn::Path) {
    let written = runtime.to_token_stream().to_string();
    assert_eq!(
        spanned_runtime(&runtime, Span::call_site()).to_string(),
        written
    );
}
