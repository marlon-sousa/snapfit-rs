use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::test_support::through_a_macro;

/// The type `tokens` writes, as a macro passes it, in a group of its own.
fn passed(tokens: proc_macro2::TokenStream) -> syn::Type {
    syn::parse2(through_a_macro(tokens)).unwrap()
}

#[rstest]
#[case::arc_of_dyn(parse_quote!(Arc<dyn Store>), TypeShape::ArcTraitObject)]
#[case::arc_of_dyn_by_path(
    parse_quote!(std::sync::Arc<dyn Store + Send + Sync>),
    TypeShape::ArcTraitObject
)]
#[case::arc_of_dyn_through_a_macro(
    {
        let object = through_a_macro(quote!(dyn Store));
        parse_quote!(Arc<#object>)
    },
    TypeShape::ArcTraitObject
)]
#[case::arc_of_a_type_holding_dyn(parse_quote!(Arc<Archive<dyn Store>>), TypeShape::TraitObject)]
#[case::boxed_dyn_in_parentheses(parse_quote!((Box<dyn Store>)), TypeShape::TraitObject)]
#[case::boxed_dyn(parse_quote!(Box<dyn Store + Send>), TypeShape::TraitObject)]
#[case::arc_of_dyn_passed_whole(passed(quote!(Arc<dyn Store>)), TypeShape::ArcTraitObject)]
#[case::arc(parse_quote!(Arc<Store>), TypeShape::Arc)]
#[case::raw_arc_by_path(parse_quote!(std::r#sync::r#Arc<Store>), TypeShape::Arc)]
#[case::arc_passed_whole(passed(quote!(Arc<Store>)), TypeShape::Arc)]
#[case::arc_of_dyn_in_parentheses(parse_quote!((Arc<dyn Store>)), TypeShape::ArcTraitObject)]
#[case::arc_in_two_pairs_of_parentheses(parse_quote!(((Arc<Store>))), TypeShape::Arc)]
#[case::arc_in_parentheses_passed_whole(passed(quote!((Arc<Store>))), TypeShape::Arc)]
#[case::rc(parse_quote!(std::rc::Rc<Store>), TypeShape::Value)]
#[case::value(parse_quote!(Store), TypeShape::Value)]
#[case::arc_of_shelf_of_arc_of_dyn(
    parse_quote!(Arc<Shelf<Arc<dyn Store>>>),
    TypeShape::ArcKeepsTraitObject
)]
#[case::shelf_of_box(parse_quote!(Shelf<Box<dyn Store>>), TypeShape::KeepsTraitObject)]
#[case::shelf_of_static_reference(
    parse_quote!(Shelf<&'static dyn Store>),
    TypeShape::KeepsTraitObject
)]
#[case::arc_of_shelf_of_passed_arc(
    {
        let arc = through_a_macro(quote!(Arc<dyn Store>));
        parse_quote!(Arc<Shelf<#arc>>)
    },
    TypeShape::ArcKeepsTraitObject
)]
#[case::arc_of_box(parse_quote!(Arc<Box<dyn Store>>), TypeShape::TraitObject)]
#[case::static_reference(parse_quote!(&'static dyn Store), TypeShape::TraitObject)]
#[case::arc_of_static_reference(parse_quote!(Arc<&'static dyn Store>), TypeShape::TraitObject)]
fn a_type_whose_value_is_dyn_is_a_trait_object_and_one_that_keeps_it_deeper_is_not(
    #[case] ty: syn::Type,
    #[case] shape: TypeShape,
) {
    assert_eq!(type_shape(&ty), shape);
}

#[rstest]
#[case::imported(parse_quote!(Arc<Config>))]
#[case::through_a_macro(passed(quote!(std::sync::Arc<Config>)))]
#[case::by_path(parse_quote!(std::sync::Arc<Config>))]
#[case::in_parentheses(parse_quote!((Arc<Config>)))]
#[case::by_absolute_path(parse_quote!(::std::sync::Arc<Config>))]
#[case::from_alloc(parse_quote!(alloc::sync::Arc<Config>))]
fn a_std_arc_path_has_an_inner_type(#[case] ty: syn::Type) {
    let inner = arc_inner_type(&ty).unwrap();
    assert_eq!(compact_type_tokens(quote!(#inner)), "Config");
}

#[rstest]
#[case::vec(parse_quote!(Vec<Config>))]
#[case::rc(parse_quote!(std::rc::Rc<Config>))]
#[case::from_the_root(parse_quote!(::Arc<Config>))]
#[case::own_module(parse_quote!(my::Arc<Config>))]
#[case::with_an_allocator(parse_quote!(Arc<Config, Global>))]
fn nothing_else_has_an_inner_type(#[case] ty: syn::Type) {
    assert!(arc_inner_type(&ty).is_none());
}

#[rstest]
#[case::plain(parse_quote!(Db))]
#[case::in_parentheses(parse_quote!((Db)))]
#[case::arc_in_parentheses(parse_quote!((Arc<Db>)))]
#[case::in_parentheses_inside_an_arc(parse_quote!(Arc<(Db)>))]
#[case::in_parentheses_through_a_macro(passed(quote!((Arc<Db>))))]
fn a_single_name_is_read_as_one_inside_an_arc_a_macro_or_parentheses(#[case] ty: syn::Type) {
    assert_eq!(
        written_type(&ty),
        WrittenType::Name(TypeName::new("Db").unwrap())
    );
}

#[rstest]
#[case::plain(parse_quote!(self::Db))]
#[case::in_parentheses(parse_quote!((self::Db)))]
#[case::in_parentheses_inside_an_arc(parse_quote!(Arc<(self::Db)>))]
fn a_path_is_read_as_one_inside_an_arc_or_parentheses(#[case] ty: syn::Type) {
    assert_eq!(
        written_type(&ty),
        WrittenType::Path {
            last: TypeName::new("Db").unwrap(),
            written: "self::Db".to_owned(),
        }
    );
}
