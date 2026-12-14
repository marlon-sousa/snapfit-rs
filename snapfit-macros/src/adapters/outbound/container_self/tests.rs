use proc_macro2::Span;
use quote::quote;
use rstest::rstest;

use super::container_self;

/// Each `Self`, at any depth of groups, names the container; `self` and
/// words that only contain `Self` stay as written.
#[rstest]
#[case::bare(quote!(Self), "Shop")]
#[case::in_a_generic(quote!(Tag<Self>), "Tag < Shop >")]
#[case::in_nested_groups(quote!({ (Self, [Self]) }), "{ (Shop , [Shop]) }")]
#[case::in_a_path(quote!(Self::make()), "Shop :: make ()")]
#[case::lowercase_and_longer_words(quote!(self.selfish(SelfTag)), "self . selfish (SelfTag)")]
#[case::empty(quote!(), "")]
fn every_self_names_the_container(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] expected: &str,
) {
    let container = proc_macro2::Ident::new("Shop", Span::call_site());
    assert_eq!(container_self(tokens, &container).to_string(), expected);
}
