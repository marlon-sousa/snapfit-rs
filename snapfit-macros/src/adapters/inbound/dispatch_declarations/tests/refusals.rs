use rstest::rstest;
use syn::parse_quote;

use super::*;

#[rstest]
#[case::bare(
    parse_quote!(#[static_dispatch_for]),
    "static_dispatch_for cannot be read: it needs its settings in parentheses"
)]
#[case::after_an_equals_sign(
    parse_quote!(#[static_dispatch_for = "Db"]),
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not after '='"
)]
#[case::in_square_brackets(
    parse_quote!(#[static_dispatch_for[Database as Store]]),
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Store)"
)]
#[case::in_braces(
    parse_quote!(#[static_dispatch_for{Database as Store}]),
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not in braces; write it as static_dispatch_for(Database as Store)"
)]
#[case::extension_in_square_brackets(
    parse_quote!(#[extend_static_dispatch[Db, [A]]]),
    "extend_static_dispatch cannot be read: it takes its settings in parentheses, not in square brackets; write it as extend_static_dispatch(Db, [A])"
)]
#[case::a_trait_through_a_macro(
    { let tr = crate::test_support::through_a_macro(quote::quote!(Database)); parse_quote!(#[static_dispatch_for[#tr as Db]]) },
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Db)"
)]
#[case::empty_entries_in_square_brackets(
    parse_quote!(#[extend_static_dispatch[Db,, [A,, B]]]),
    "extend_static_dispatch cannot be read: it takes its settings in parentheses, not in square brackets; write it as extend_static_dispatch(Db, [A, B])"
)]
#[case::only_empty_entries_in_braces(
    parse_quote!(#[static_dispatch_for{,,}]),
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not in braces; write it as static_dispatch_for(Database as Db)"
)]
#[case::empty_square_brackets(
    parse_quote!(#[static_dispatch_for[]]),
    "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Db)"
)]
#[case::extension_in_empty_braces(
    parse_quote!(#[extend_static_dispatch{}]),
    "extend_static_dispatch cannot be read: it takes its settings in parentheses, not in braces; write it as extend_static_dispatch(Db, [Mock])"
)]
#[case::empty(
    parse_quote!(#[static_dispatch_for()]),
    "static_dispatch_for cannot be read: unexpected end of input"
)]
#[case::no_name(
    parse_quote!(#[static_dispatch_for(Database)]),
    "static_dispatch_for needs the name the fields write"
)]
#[case::words_after_the_name(
    parse_quote!(#[static_dispatch_for(Database as Db Extra)]),
    "static_dispatch_for cannot be read: it found Extra after the name, where only a closing comma may follow"
)]
#[case::path_name(
    parse_quote!(#[static_dispatch_for(Database as shop::Db)]),
    "static_dispatch_for names the dispatched type through the path shop::Db"
)]
#[case::setting_after(
    parse_quote!(#[static_dispatch_for(Database as Db, extra = [A])]),
    "static_dispatch_for takes the trait and its name and nothing else, not extra; remove extra"
)]
#[case::second_trait(
    parse_quote!(#[static_dispatch_for(Database as Db, Sqlite)]),
    "nothing else, not Sqlite; remove Sqlite"
)]
#[case::parentheses(
    parse_quote!(#[extend_static_dispatch(Db, (A))]),
    "extend_static_dispatch takes its implementations in square brackets, not (A)"
)]
#[case::inferred_type(
    parse_quote!(#[extend_static_dispatch(Db, [_])]),
    "_ in extend_static_dispatch is not a type the container can name"
)]
#[case::path_type(
    parse_quote!(#[extend_static_dispatch(shop::Db, [A])]),
    "extend_static_dispatch names the dispatched type through the path shop::Db"
)]
#[case::no_list(
    parse_quote!(#[extend_static_dispatch(Db)]),
    "extend_static_dispatch(Db) needs the implementations it adds"
)]
#[case::empty_entry(
    parse_quote!(#[extend_static_dispatch(Db, [A, , B])]),
    "extend_static_dispatch cannot be read: its list has an empty entry, a comma with no type before it"
)]
#[case::two_lists(
    parse_quote!(#[extend_static_dispatch(Db, [A], [B])]),
    "extend_static_dispatch cannot be read: it takes one list after the name, and found [B] after it"
)]
fn each_attribute_that_cannot_be_read_is_refused_with_what_it_lacks(
    #[case] attr: syn::Attribute,
    #[case] expected: &str,
) {
    let found = problems(vec![attr]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains(expected), "{found:?}");
}

#[test]
fn every_problem_of_every_attribute_is_reported_at_its_own_position() {
    let errors: Vec<_> = read(vec![
        parse_quote!(#[static_dispatch_for(Database, extras = [A], extra = [B])]),
        parse_quote!(#[extend_static_dispatch(shop::Db, [impl Database])]),
    ])
    .unwrap_err()
    .into_iter()
    .collect();

    let positions: Vec<_> = errors.iter().map(DomainError::attribute_position).collect();
    assert_eq!(
        positions,
        [0, 0, 0, 1, 1].map(|index| Some(AttributePosition(index)))
    );
    assert!(matches!(
        errors.as_slice(),
        [
            DomainError::StaticDispatch(StaticDispatchProblem::WithoutName { .. }),
            DomainError::StaticDispatch(StaticDispatchProblem::UnknownSetting { .. }),
            DomainError::StaticDispatch(StaticDispatchProblem::UnknownSetting { .. }),
            DomainError::StaticDispatch(StaticDispatchProblem::NameAsPath { .. }),
            DomainError::StaticDispatch(StaticDispatchProblem::NotAType { .. }),
        ]
    ));
}

#[test]
fn a_declaration_repeated_in_other_brackets_is_refused_for_each_copy_s_brackets() {
    let found = problems(vec![
        parse_quote!(#[static_dispatch_for[Database as Db]]),
        parse_quote!(#[static_dispatch_for{Database as Db}]),
    ]);

    assert_eq!(
        found,
        [
            "static_dispatch_for cannot be read: it takes its settings in parentheses, not in square brackets; write it as static_dispatch_for(Database as Db)",
            "static_dispatch_for cannot be read: it takes its settings in parentheses, not in braces; write it as static_dispatch_for(Database as Db)",
        ]
    );
}
