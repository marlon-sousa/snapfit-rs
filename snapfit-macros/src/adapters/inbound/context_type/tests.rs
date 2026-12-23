use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::context_of;
use crate::domain::{Borrowing, SelfMention, StrayLifetime};
use crate::test_support::through_a_macro;

mod plain;

fn read(tokens: TokenStream) -> crate::domain::Context {
    context_of(&syn::parse2(tokens).unwrap()).unwrap()
}

#[rstest]
#[case::owned(quote!(ReportRequest), Borrowing::Owned)]
#[case::shared(quote!(&ReportRequest), Borrowing::Shared)]
#[case::placeholder(quote!(&'_ ReportRequest), Borrowing::Shared)]
#[case::named(quote!(&'a ReportRequest), Borrowing::Shared)]
#[case::shared_static(quote!(&'static ReportRequest), Borrowing::SharedStatic)]
#[case::exclusive(quote!(&mut ReportRequest), Borrowing::Exclusive)]
#[case::through_a_macro(through_a_macro(quote!(&ReportRequest)), Borrowing::Shared)]
fn the_outer_reference_says_how_the_getter_takes_the_context(
    #[case] written: TokenStream,
    #[case] borrowing: Borrowing,
) {
    assert_eq!(read(written).borrowing, borrowing);
}

fn named(name: &str) -> StrayLifetime {
    StrayLifetime::Named(name.to_string())
}

#[rstest]
#[case::shared(quote!(&ReportRequest), vec![])]
#[case::placeholder_of_the_reference(quote!(&'_ ReportRequest), vec![])]
#[case::static_everywhere(quote!(&'static Request<'static>), vec![])]
#[case::named_reference(quote!(&'a ReportRequest), vec![named("'a")])]
#[case::named_argument(quote!(Request<'a>), vec![named("'a")])]
#[case::placeholder_argument(quote!(Request<'_>), vec![StrayLifetime::Placeholder])]
#[case::placeholder_behind_a_reference(quote!(&Request<'_>), vec![StrayLifetime::Placeholder])]
#[case::inner_reference(quote!(&&ReportRequest), vec![StrayLifetime::LeftOut])]
#[case::object_bound(quote!(Box<dyn Report + 'a>), vec![named("'a")])]
fn every_lifetime_but_static_and_the_outer_references_own_is_stray(
    #[case] written: TokenStream,
    #[case] strays: Vec<StrayLifetime>,
) {
    assert_eq!(read(written).stray_lifetimes, strays);
}

#[rstest]
#[case::left_out_twice(quote!((&A, &B)), vec![StrayLifetime::LeftOut])]
#[case::named_twice(quote!((&'a R, &'b R, &'a R)), vec![named("'a"), named("'b")])]
#[case::placeholder_twice(
    quote!((&'_ R, &R, &'_ R)),
    vec![StrayLifetime::Placeholder, StrayLifetime::LeftOut]
)]
fn each_stray_lifetime_is_kept_once_in_the_order_first_met(
    #[case] written: TokenStream,
    #[case] strays: Vec<StrayLifetime>,
) {
    assert_eq!(read(written).stray_lifetimes, strays);
}

#[rstest]
#[case::fn_trait(quote!(Box<dyn Fn(&str) -> String>))]
#[case::fn_mut_trait(quote!(&dyn FnMut(&'a str)))]
#[case::fn_once_trait(quote!(Box<dyn FnOnce(&str, &str)>))]
#[case::fn_type(quote!(fn(&str) -> &str))]
#[case::higher_ranked_fn_type(quote!(&for<'a> fn(&'a str)))]
#[case::higher_ranked_fn_trait(quote!(Box<dyn for<'a> Fn(&'a str) -> &'a str>))]
#[case::higher_ranked_fn_mut_trait(quote!(&dyn for<'a> FnMut(&'a str)))]
fn the_lifetimes_of_fn_types_and_the_fn_traits_are_their_own(#[case] written: TokenStream) {
    assert_eq!(read(written).stray_lifetimes, vec![]);
}

#[rstest]
#[case::absent(quote!(ReportRequest), SelfMention::Absent)]
#[case::behind_a_reference(quote!(&Self), SelfMention::Present)]
#[case::type_argument(quote!(Vec<Self>), SelfMention::Present)]
#[case::fn_trait_argument(quote!(Box<dyn Fn(Self)>), SelfMention::Present)]
fn self_anywhere_in_the_context_is_seen(
    #[case] written: TokenStream,
    #[case] mention: SelfMention,
) {
    assert_eq!(read(written).self_mention, mention);
}

#[rstest]
#[case::placeholder(quote!(&'_ ReportRequest))]
#[case::through_a_macro(through_a_macro(quote!(&ReportRequest)))]
#[case::name_through_a_macro({
    let name = through_a_macro(quote!(ReportRequest));
    quote!(&#name)
})]
#[case::raw(quote!(&r#ReportRequest))]
#[case::in_parentheses(quote!((&'_ ReportRequest)))]
#[case::name_in_parentheses(quote!(&(ReportRequest)))]
#[case::raw_through_a_macro(through_a_macro(quote!(&'_ r#ReportRequest)))]
fn two_spellings_read_the_same_way_compare_equal(#[case] written: TokenStream) {
    assert_eq!(
        read(written).compared,
        read(quote!(&ReportRequest)).compared
    );
}

#[test]
fn a_raw_keyword_type_passed_whole_by_a_macro_compares_equal_to_it_written_by_hand() {
    assert_eq!(
        read(through_a_macro(quote!(&'_ r#type))).compared,
        read(quote!(&r#type)).compared
    );
}

#[rstest]
#[case::type_argument(|r: TokenStream| quote!(Option<#r>), quote!(Option<Request>))]
#[case::trait_argument(|r: TokenStream| quote!(&dyn Lookup<#r>), quote!(&dyn Lookup<Request>))]
#[case::fn_trait_argument(|r: TokenStream| quote!(Box<dyn Fn(#r)>), quote!(Box<dyn Fn(Request)>))]
#[case::associated_type_binding(
    |r: TokenStream| quote!(Box<dyn Iterator<Item = #r>>),
    quote!(Box<dyn Iterator<Item = Request>>)
)]
#[case::fn_type_argument(|r: TokenStream| quote!(fn(#r)), quote!(fn(Request)))]
#[case::qualified_self(|r: TokenStream| quote!(<#r as Tr>::X), quote!(<Request as Tr>::X))]
#[case::placeholder_reference(|r: TokenStream| quote!(&'_ #r), quote!(&Request))]
fn a_type_a_macro_passes_is_compared_as_typed_by_hand_wherever_it_is(
    #[case] by_macro: fn(TokenStream) -> TokenStream,
    #[case] by_hand: TokenStream,
) {
    let by_macro = by_macro(through_a_macro(quote!(Request)));
    assert_eq!(read(by_macro).compared, read(by_hand).compared);
}

#[test]
fn a_trait_object_with_several_bounds_a_macro_passes_is_compared_as_typed_by_hand() {
    let object = through_a_macro(quote!(dyn Lookup + Send));
    assert_eq!(
        read(quote!(&'_ #object)).compared,
        read(quote!(&(dyn Lookup + Send))).compared
    );
}

#[rstest]
#[case::path(quote!(&self::ReportRequest))]
#[case::static_reference(quote!(&'static ReportRequest))]
#[case::owned(quote!(ReportRequest))]
fn other_spellings_of_one_type_compare_different(#[case] written: TokenStream) {
    assert_ne!(
        read(written).compared,
        read(quote!(&ReportRequest)).compared
    );
}

#[test]
fn the_context_is_shown_as_written() {
    assert_eq!(
        read(quote!(&'a Request<'_>)).shown.as_str(),
        "&'a Request<'_>"
    );
}
