use rstest::rstest;
use syn::parse_quote;

use super::super::*;

#[rstest]
#[case::a_lifetime_after_a_type(parse_quote!(&'b Foo<u8, 'b>), "&'b Foo<u8, 'b>")]
#[case::a_lifetime_between_types(parse_quote!(Foo<u8, 'b, u16>), "Foo<u8, 'b, u16>")]
#[case::a_lifetime_after_a_binding(parse_quote!(dyn Foo<Item = u8, 'b>), "dyn Foo<Item = u8, 'b>")]
#[case::a_qualified_path(parse_quote!(<Foo<u8, 'a> as Bar<u8, 'b>>::C<u16, 'c>), "<Foo<u8, 'a> as Bar<u8, 'b>>::C<u16, 'c>")]
fn a_type_is_quoted_with_its_generic_arguments_in_the_order_written(
    #[case] ty: syn::Type,
    #[case] written: &str,
) {
    assert_eq!(quoted_type(&ty), written);
}

#[test]
fn a_path_is_quoted_with_its_generic_arguments_in_the_order_written() {
    let path: syn::Path = parse_quote!(a::b::<u8, 'b>);
    assert_eq!(quoted_path(&path), "a::b::<u8, 'b>");
}

#[test]
fn a_value_is_quoted_with_its_generic_arguments_in_the_order_written() {
    let expr: syn::Expr = parse_quote!(Foo::<u8, 'b>::new);
    assert_eq!(quoted_expr(&expr), "Foo::<u8, 'b>::new");
}
