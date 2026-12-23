use rstest::rstest;

use super::super::*;

use syn::parse_quote;

#[rstest]
#[case::a_comparison(parse_quote!(a < b), "a < b")]
#[case::a_bitwise_and(parse_quote!(x & y), "x & y")]
#[case::a_difference(parse_quote!(a - b), "a - b")]
#[case::a_product(parse_quote!(a * b), "a * b")]
#[case::a_question_mark(parse_quote!(a?), "a?")]
#[case::a_negative_number(parse_quote!(-1), "-1")]
#[case::a_reference(parse_quote!(&config), "&config")]
#[case::a_path(parse_quote!(Db::connect), "Db::connect")]
#[case::a_turbofish(parse_quote!(Vec::<u8>::new), "Vec::<u8>::new")]
#[case::a_call(parse_quote!(open(a, b)), "open(a, b)")]
fn a_value_is_quoted_with_its_operators_spaced(#[case] expr: syn::Expr, #[case] written: &str) {
    assert_eq!(quoted_expr(&expr), written);
}

#[test]
fn values_listed_are_quoted_each_in_its_written_order_with_their_commas() {
    let list: syn::punctuated::Punctuated<syn::Expr, syn::Token![,]> =
        parse_quote!(a::<u8, 'b>, x,);
    assert_eq!(quoted_values(&list), "a::<u8, 'b>, x,");
}

#[test]
fn fields_in_braces_are_quoted_in_their_written_order() {
    let braced: syn::ExprStruct = parse_quote!(builder { start: a::<u8, 'b> });
    assert_eq!(quoted_fields(&braced.fields), "start: a::<u8, 'b>");
}
