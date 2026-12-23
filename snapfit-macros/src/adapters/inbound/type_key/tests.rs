use quote::quote;
use rstest::rstest;

use super::*;
use crate::test_support::through_a_macro;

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
    assert_eq!(type_key(raw), type_key(plain));
}

#[test]
fn a_type_passed_by_a_macro_has_the_key_of_the_type_written_by_hand() {
    let passed = through_a_macro(quote!(r#Memory));

    assert_eq!(
        type_key(quote!(Arc<#passed>)),
        type_key(quote!(Arc<Memory>))
    );
}

#[rstest]
#[case::other_name(quote!(Memory), quote!(Disk))]
#[case::other_path(quote!(store::Memory), quote!(cache::Memory))]
fn types_spelt_differently_have_different_keys(
    #[case] one: TokenStream,
    #[case] other: TokenStream,
) {
    assert_ne!(type_key(one), type_key(other));
}
