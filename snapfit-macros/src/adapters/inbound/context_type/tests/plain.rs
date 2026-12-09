//! Unit tests: a reference context's plain spelling, and when it leaves a
//! lifetime undeclared.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::read;

/// The spelling of a reference context with its own lifetime and `mut`
/// left out, when it leaves no lifetime undeclared.
fn plain(written: TokenStream) -> Option<String> {
    read(written)
        .plain_reference
        .filter(|plain| plain.borrowed_lifetimes.is_none())
        .map(|plain| plain.spelling.to_string())
}

#[rstest]
#[case::exclusive(quote!(&mut Address), "&Address")]
#[case::named(quote!(&'a Address), "&Address")]
#[case::named_exclusive(quote!(&'a mut Vec<Address>), "&Vec<Address>")]
#[case::static_exclusive(quote!(&'static mut Address), "&'static Address")]
#[case::placeholder_fn_trait(quote!(&'_ dyn Fn(&str) -> String), "&dyn Fn(&str) -> String")]
#[case::static_fn_type(quote!(&'static mut fn(&'static str)), "&'static fn(&'static str)")]
#[case::placeholder_inside(quote!(&'_ mut dyn Fn(&'_ str)), "&dyn Fn(&'_ str)")]
fn a_references_plain_spelling_is_free_when_it_leaves_no_lifetime_undeclared(
    #[case] written: TokenStream,
    #[case] expected: &str,
) {
    assert_eq!(plain(written).as_deref(), Some(expected));
}

#[rstest]
#[case::owned(quote!(Address))]
#[case::reference_to_a_reference(quote!(&mut &Address))]
#[case::lifetime_in_an_argument(quote!(&'a Request<'a>))]
#[case::lifetime_in_a_fn_trait(quote!(&'a mut dyn Fn(&'a str)))]
#[case::lifetime_in_a_fn_type(quote!(&'a mut fn(&'a str)))]
#[case::raw_outer_lifetime(quote!(&'r#a mut fn(&'a str)))]
#[case::raw_inner_lifetime(quote!(&'a mut fn(&'r#a str)))]
fn a_context_that_is_no_reference_or_would_leave_a_lifetime_undeclared_has_no_plain_spelling(
    #[case] written: TokenStream,
) {
    assert_eq!(plain(written), None);
}
