use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::super::*;

use crate::test_support::through_a_macro;

#[rstest]
#[case::a_reference_to_a_reference(quote!(& &u8), "&&u8")]
#[case::a_double_reference(quote!(&&u8), "&&u8")]
#[case::a_maybe_sized_bound(quote!(Box<dyn Foo + ?Sized>), "Box<dyn Foo + ?Sized>")]
#[case::a_maybe_sized_bound_first(quote!(impl ?Sized + Foo), "impl ?Sized + Foo")]
#[case::a_pointer_to_a_pointer(quote!(*const *mut u8), "*const *mut u8")]
#[case::a_reference_in_an_array(quote!([&u8; 2]), "[&u8; 2]")]
fn a_prefix_is_written_against_what_it_applies_to(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::a_type_macro_with_braces(quote!(Vec<ty!{}>), "Vec<ty!{}>")]
#[case::a_type_macro_holding_a_type(quote!(m!{Vec<u8>}), "m!{ Vec<u8> }")]
#[case::the_never_type(quote!(fn() -> !), "fn() -> !")]
#[case::the_never_type_as_an_argument(quote!(Result<u8, !>), "Result<u8, !>")]
#[case::nested_generics_closed_together(quote!(Vec<Vec<Vec<u8>>>), "Vec<Vec<Vec<u8>>>")]
#[case::generics_closed_before_an_equals_sign(quote!(dyn Iterator<Item = Vec<u8>>), "dyn Iterator<Item = Vec<u8>>")]
#[case::a_lifetime_bound(quote!(dyn A + 'a), "dyn A + 'a")]
#[case::a_closure_trait(quote!(impl Fn() -> T), "impl Fn() -> T")]
#[case::nested_qualified_paths(quote!(<<A as B>::C as D>::E), "<<A as B>::C as D>::E")]
#[case::raw_identifiers(quote!(r#type::r#Foo<r#u8>), "r#type::r#Foo<r#u8>")]
#[case::a_higher_ranked_function(quote!(for<'a> fn(&'a u8) -> &'a u8), "for<'a> fn(&'a u8) -> &'a u8")]
#[case::a_variadic_function(quote!(unsafe extern "C" fn(u8, ...)), r#"unsafe extern "C" fn(u8, ...)"#)]
#[case::a_generic_associated_type(quote!(dyn Trait<Assoc<u8> = u8>), "dyn Trait<Assoc<u8> = u8>")]
#[case::precise_capturing(quote!(impl Trait + use<'a, T>), "impl Trait + use<'a, T>")]
#[case::a_difference_quoted_as_a_type(quote!(x - 1), "x - 1")]
#[case::a_product_quoted_as_a_type(quote!(x * 2), "x * 2")]
#[case::a_bitwise_and_quoted_as_a_type(quote!(x & y), "x & y")]
#[case::a_comparison_quoted_as_a_type(quote!(1 < 2), "1 < 2")]
#[case::a_comparison_of_words_quoted_as_a_type(quote!(a < b), "a < b")]
fn a_type_is_written_as_a_person_writes_it(#[case] tokens: TokenStream, #[case] written: &str) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[test]
fn generic_arguments_a_macro_passed_are_written_as_by_hand() {
    let passed = through_a_macro(quote!(HashMap<u8, u16>));
    assert_eq!(
        compact_type_tokens(quote!(Vec<#passed>)),
        "Vec<HashMap<u8, u16>>"
    );
}
