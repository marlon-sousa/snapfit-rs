use darling::FromMeta;
use rstest::rstest;
use syn::parse_quote;

use super::*;
use crate::domain::Brackets;

fn read(meta: syn::Meta) -> darling::Result<Enclosable<bool>> {
    Enclosable::from_meta(&meta)
}

#[rstest]
#[case::parentheses(parse_quote!(introspection(true)), Enclosure::Parentheses, Some(true))]
#[case::square_brackets(
    parse_quote!(introspection[false]),
    Enclosure::Brackets(Brackets::Square),
    Some(false)
)]
#[case::braces(parse_quote!(introspection{true}), Enclosure::Brackets(Brackets::Curly), Some(true))]
#[case::empty(parse_quote!(introspection()), Enclosure::Parentheses, None)]
#[case::not_the_value(parse_quote!(introspection[yes]), Enclosure::Brackets(Brackets::Square), None)]
#[case::two_values(parse_quote!(introspection(true, false)), Enclosure::Parentheses, None)]
fn brackets_after_the_word_are_read_with_the_value_they_hold(
    #[case] meta: syn::Meta,
    #[case] enclosure: Enclosure,
    #[case] inside: Option<bool>,
) {
    assert_eq!(
        read(meta).unwrap(),
        Enclosable::Enclosed { enclosure, inside }
    );
}

#[rstest]
#[case::assigned(parse_quote!(introspection = true), true)]
#[case::bare(parse_quote!(introspection), true)]
#[case::assigned_false(parse_quote!(introspection = false), false)]
fn every_other_shape_is_read_by_the_values_own_reader(
    #[case] meta: syn::Meta,
    #[case] value: bool,
) {
    assert_eq!(read(meta).unwrap(), Enclosable::Value(value));
}

#[test]
fn a_value_its_own_reader_refuses_is_still_refused() {
    assert!(read(parse_quote!(introspection = 3)).is_err());
}
