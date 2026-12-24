use quote::{ToTokens, quote};
use rstest::rstest;

use super::*;
use crate::test_support::through_a_macro;

/// The key of the type `written` reads as.
fn key(written: impl ToTokens) -> TypeKey {
    type_key(&syn::parse2(written.to_token_stream()).unwrap())
}

#[rstest]
#[case::raw_name(quote!(r#Memory), quote!(Memory))]
#[case::raw_path(quote!(crate::r#store::r#Memory), quote!(crate::store::Memory))]
#[case::raw_generic_argument(quote!(Cache<r#Order>), quote!(Cache<Order>))]
#[case::raw_inside_a_reference(quote!(&'static r#Request), quote!(&'static Request))]
#[case::raw_inside_parentheses(quote!(fn(r#Order) -> r#Receipt), quote!(fn(Order) -> Receipt))]
fn a_type_spelt_raw_has_the_key_of_its_plain_spelling(
    #[case] raw: TokenStream,
    #[case] plain: TokenStream,
) {
    assert_eq!(key(raw), key(plain));
}

#[test]
fn a_type_passed_by_a_macro_has_the_key_of_the_type_written_by_hand() {
    let passed = through_a_macro(quote!(r#Memory));

    assert_eq!(key(quote!(Arc<#passed>)), key(quote!(Arc<Memory>)));
}

#[rstest]
#[case::other_name(quote!(Memory), quote!(Disk))]
#[case::other_path(quote!(store::Memory), quote!(cache::Memory))]
fn types_spelt_differently_have_different_keys(
    #[case] one: TokenStream,
    #[case] other: TokenStream,
) {
    assert_ne!(key(one), key(other));
}

#[rstest]
#[case::whole(quote!((Memory)), quote!(Memory))]
#[case::twice(quote!(((Memory))), quote!(Memory))]
#[case::generic_argument(quote!(Cache<(Order)>), quote!(Cache<Order>))]
#[case::borrowed(quote!(&'static (Request)), quote!(&'static Request))]
#[case::trait_object(quote!(Arc<(dyn Reader)>), quote!(Arc<dyn Reader>))]
#[case::several_bounds(quote!(Arc<(dyn Reader + Send)>), quote!(Arc<dyn Reader + Send>))]
#[case::bound(quote!(&dyn (Reader)), quote!(&dyn Reader))]
#[case::one_of_several_bounds(quote!(&(dyn (Reader) + Send)), quote!(&(dyn Reader + Send)))]
#[case::bound_with_a_lifetime_of_its_own(
    quote!(Box<dyn (for<'a> Fn(&'a str) -> String) + Send>),
    quote!(Box<dyn for<'a> Fn(&'a str) -> String + Send>)
)]
#[case::associated_type(quote!(Box<dyn Iterator<Item = (u8)>>), quote!(Box<dyn Iterator<Item = u8>>))]
#[case::qualified_self(
    quote!(<(Vec<u8>) as IntoIterator>::Item),
    quote!(<Vec<u8> as IntoIterator>::Item)
)]
#[case::behind_a_pointer(
    quote!(*const (dyn (Reader) + Send)),
    quote!(*const (dyn Reader + Send))
)]
#[case::fn_argument(quote!(fn((Order)) -> (Receipt)), quote!(fn(Order) -> Receipt))]
#[case::in_a_tuple(quote!(((Order), Receipt)), quote!((Order, Receipt)))]
#[case::through_a_macro(through_a_macro(quote!((Memory))), quote!(Memory))]
fn a_type_in_parentheses_has_the_key_of_the_type_inside_them(
    #[case] written: TokenStream,
    #[case] plain: TokenStream,
) {
    assert_eq!(key(written), key(plain));
}

#[rstest]
#[case::one_element_tuple(quote!((Order,)), quote!(Order))]
#[case::bounds_of_what_a_function_returns(
    quote!(Box<dyn Fn() -> &'static (dyn Reader) + Send>),
    quote!(Box<dyn Fn() -> &'static (dyn Reader + Send)>)
)]
#[case::bounds_of_what_a_returned_function_returns(
    quote!(Box<dyn Fn() -> (dyn Fn() -> &'static Order) + Send>),
    quote!(Box<dyn Fn() -> (dyn Fn() -> &'static Order + Send)>)
)]
fn parentheses_that_change_the_type_keep_the_keys_apart(
    #[case] one: TokenStream,
    #[case] other: TokenStream,
) {
    assert_ne!(key(one), key(other));
}
