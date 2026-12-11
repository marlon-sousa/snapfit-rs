use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::a_path(parse_quote!(Session), TypeSpelling::Written)]
#[case::a_type_macro(parse_quote!(session_type!()), TypeSpelling::ThroughMacro)]
#[case::a_nested_type_macro(parse_quote!(Wrapper<session_type!()>), TypeSpelling::ThroughMacro)]
#[case::an_impl_trait(parse_quote!(impl Display), TypeSpelling::Unnameable)]
#[case::a_nested_impl_trait(parse_quote!(Box<impl Display>), TypeSpelling::Unnameable)]
#[case::an_impl_trait_beside_a_type_macro(
    parse_quote!(Pair<impl Display, session_type!()>),
    TypeSpelling::Unnameable
)]
fn a_type_is_written_out_unless_it_holds_a_type_macro_or_an_impl_trait(
    #[case] ty: syn::Type,
    #[case] expected: TypeSpelling,
) {
    assert_eq!(type_spelling(&ty), expected);
}
