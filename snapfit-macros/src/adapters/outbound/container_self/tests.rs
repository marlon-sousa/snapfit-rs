use proc_macro2::Span;
use quote::quote;
use rstest::rstest;

use super::container_self;

/// Each `Self`, at any depth of groups, names the container; `self`, words
/// that only contain `Self`, and a `Self` in an item of its own stay as
/// written.
#[rstest]
#[case::bare(quote!(Self), "Shop")]
#[case::in_a_generic(quote!(Tag<Self>), "Tag < Shop >")]
#[case::in_nested_groups(quote!({ (Self, [Self]) }), "{ (Shop , [Shop]) }")]
#[case::in_a_path(quote!(Self::make()), "Shop :: make ()")]
#[case::lowercase_and_longer_words(quote!(self.selfish(SelfTag)), "self . selfish (SelfTag)")]
#[case::empty(quote!(), "")]
#[case::impl_trait_type(quote!(impl AsRef<Self>), "impl AsRef < Shop >")]
#[case::impl_trait_field(quote!(a: impl AsRef<Self>, b: Self), "a : impl AsRef < Shop > , b : Shop")]
#[case::nested_impl(
    quote!(Label<{ struct K; impl K { fn f() -> Self { K } } Self::V }>),
    "Label < { struct K ; impl K { fn f () -> Self { K } } Shop :: V } >"
)]
#[case::nested_trait_enum_union(
    quote!({ trait T { fn f() -> Self; } enum E { A(Box<Self>) } union U { a: u8 } Self }),
    "{ trait T { fn f () -> Self ; } enum E { A (Box < Self >) } union U { a : u8 } Shop }"
)]
fn every_self_names_the_container(
    #[case] tokens: proc_macro2::TokenStream,
    #[case] expected: &str,
) {
    let container = proc_macro2::Ident::new("Shop", Span::call_site());
    assert_eq!(container_self(tokens, &container).to_string(), expected);
}
