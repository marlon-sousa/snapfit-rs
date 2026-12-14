use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::*;

#[rstest]
#[case::a_group_after_a_colon(quote!(Box<dyn Iterator<Item: (Clone)>>), "Box<dyn Iterator<Item: (Clone)>>")]
#[case::a_turbofish_after_colons(quote!(Vec::<u8>::new), "Vec::<u8>::new")]
#[case::an_associated_type_bound(quote!(Box<dyn Iterator<Item: Clone>>), "Box<dyn Iterator<Item: Clone>>")]
#[case::a_field_in_braces(quote!({ start: open }), "{ start: open }")]
#[case::lifetime_bounds(quote!(Ref<'a: 'b>), "Ref<'a: 'b>")]
#[case::nested_generics(quote!(std::sync::Arc<Config<Prod>>), "std::sync::Arc<Config<Prod>>")]
#[case::a_trait_object(quote!(Arc<dyn Database + Send + Sync>), "Arc<dyn Database + Send + Sync>")]
#[case::a_group_in_generic_arguments(quote!(HashMap<u8, (c d)>), "HashMap<u8, (c d)>")]
#[case::a_function_returning_a_group(quote!(fn(u8) -> (a b)), "fn(u8) -> (a b)")]
#[case::a_mutable_reference_to_a_tuple(quote!(&mut (u8, impl Copy)), "&mut (u8, impl Copy)")]
#[case::a_raw_pointer_to_a_tuple(quote!(*const (u8, u16)), "*const (u8, u16)")]
#[case::a_lifetime_before_a_tuple(quote!(&'static (u8, (a b))), "&'static (u8, (a b))")]
#[case::a_boxed_closure(quote!(Box<dyn Fn(u8) -> u8>), "Box<dyn Fn(u8) -> u8>")]
#[case::an_associated_tuple(quote!(impl Iterator<Item = (u8, u16)>), "impl Iterator<Item = (u8, u16)>")]
#[case::a_qualified_path_after_a_lifetime(quote!(&'b <A as B>::E), "&'b <A as B>::E")]
#[case::a_qualified_path_in_a_tuple(quote!((u8, <A as B>::E, _)), "(u8, <A as B>::E, _)")]
#[case::a_qualified_path_after_mut(quote!(&'b mut <A as B>::E), "&'b mut <A as B>::E")]
#[case::a_qualified_path_after_an_arrow(quote!(fn() -> <A as B>::E), "fn() -> <A as B>::E")]
#[case::a_qualified_path_of_a_generic_type(quote!(&'b <Vec<u8>>::A), "&'b <Vec<u8>>::A")]
#[case::a_qualified_path_in_generic_arguments(quote!(Vec<<u8 as B>::C>), "Vec<<u8 as B>::C>")]
#[case::a_qualified_path_in_an_array(quote!([<A as B>::E; 2]), "[<A as B>::E; 2]")]
#[case::a_higher_ranked_binder(quote!(dyn for<'a> Fn(&'a u8)), "dyn for<'a> Fn(&'a u8)")]
#[case::a_qualified_path_as_an_array_length(quote!(([u8; <Vec<u8> as IntoIterator>::Item], _)), "([u8; <Vec<u8> as IntoIterator>::Item], _)")]
#[case::a_qualified_path_in_a_const_block(quote!(Foo<{ <A as B>::N }, _>), "Foo<{ <A as B>::N }, _>")]
#[case::a_group_after_dyn(quote!(dyn (Fn(u8)) + Send), "dyn (Fn(u8)) + Send")]
#[case::a_group_after_impl(quote!(impl (Fn(u8)) + Send), "impl (Fn(u8)) + Send")]
#[case::a_group_after_a_plus(quote!(dyn Send + (Fn(u8))), "dyn Send + (Fn(u8))")]
#[case::a_group_as_an_array_length(quote!([u8; (2)]), "[u8; (2)]")]
#[case::a_qualified_path_after_a_lifetime_in_a_tuple(quote!((&'b <A as B>::C, u8)), "(&'b <A as B>::C, u8)")]
#[case::a_qualified_path_after_mut_in_a_tuple(quote!((&mut <A as B>::C, u8)), "(&mut <A as B>::C, u8)")]
#[case::a_qualified_path_after_a_lifetime_in_generic_arguments(quote!(Vec<&'a <A as B>::C>), "Vec<&'a <A as B>::C>")]
#[case::a_tuple_after_a_lifetime_in_generic_arguments(quote!(Option<&'b (u8, u16)>), "Option<&'b (u8, u16)>")]
#[case::a_group_after_dyn_in_generic_arguments(quote!(Box<dyn (Fn(u8)) + Send>), "Box<dyn (Fn(u8)) + Send>")]
#[case::a_group_after_impl_in_generic_arguments(quote!(Box<impl (Fn(u8))>), "Box<impl (Fn(u8))>")]
#[case::a_tuple_after_a_lifetime_in_an_array(quote!([&'a (u8, u16); 2]), "[&'a (u8, u16); 2]")]
#[case::a_turbofish(quote!(Vec::<u8>), "Vec::<u8>")]
fn a_type_is_written_compactly_with_its_generics_and_trait_objects(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

#[rstest]
#[case::at_the_start(quote!(::std::Vec<u8>), "::std::Vec<u8>")]
#[case::inside_generic_arguments(quote!(Arc<::db::Pool>), "Arc<::db::Pool>")]
#[case::after_a_reference(quote!(&::db::Pool), "&::db::Pool")]
#[case::in_a_tuple(quote!((u8, ::db::Pool)), "(u8, ::db::Pool)")]
#[case::after_dyn(quote!(dyn ::db::Store), "dyn ::db::Store")]
#[case::after_a_lifetime(quote!(&'a ::db::Pool), "&'a ::db::Pool")]
#[case::after_an_arrow(quote!(fn() -> ::db::Pool), "fn() -> ::db::Pool")]
#[case::after_a_lifetime_in_generic_arguments(quote!(Option<&'a ::db::Pool>), "Option<&'a ::db::Pool>")]
#[case::after_a_raw_pointer(quote!(*const ::db::Pool), "*const ::db::Pool")]
#[case::after_a_higher_ranked_binder(quote!(Box<dyn for<'a> ::a::B<'a, _>>), "Box<dyn for<'a> ::a::B<'a, _>>")]
#[case::in_a_qualified_path(quote!(<::a::B as ::c::D>::E<_>), "<::a::B as ::c::D>::E<_>")]
#[case::after_a_plus(quote!(dyn ::a::B<_> + ::c::D), "dyn ::a::B<_> + ::c::D")]
#[case::in_an_associated_binding(quote!(::a::B<Item = ::c::D<_>>), "::a::B<Item = ::c::D<_>>")]
#[case::after_impl(quote!(impl ::a::B), "impl ::a::B")]
#[case::after_a_mutable_reference(quote!(&mut ::a::B), "&mut ::a::B")]
#[case::in_a_const_block(quote!(::a::B<{ ::c::D }, _>), "::a::B<{ ::c::D }, _>")]
#[case::after_two_references(quote!(&&::a::B<_>), "&&::a::B<_>")]
#[case::after_a_segment_ending_in_for(quote!(Cfor<'a>::B), "Cfor<'a>::B")]
fn a_path_from_the_root_is_written_without_a_space_after_its_colons(
    #[case] tokens: TokenStream,
    #[case] written: &str,
) {
    assert_eq!(compact_type_tokens(tokens), written);
}

mod expressions;
mod items;
mod types;
mod values;
mod written_order;
