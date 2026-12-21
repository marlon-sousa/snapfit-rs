use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse_quote;

use super::super::super::tests::parsed_field;
use super::messages_of;
use crate::domain::Implementation;
use crate::test_support::through_a_macro;

fn field(settings: TokenStream) -> syn::Field {
    parse_quote!(#[singleton(build = factory, #settings)] db: Arc<Db>)
}

fn listed(settings: TokenStream) -> Vec<String> {
    let dependency = parsed_field(&field(settings)).unwrap();
    assert_eq!(dependency.syntax.implementation, None);
    let Implementation::Listed(variants) = dependency.implementation else {
        panic!("a list");
    };
    variants
        .iter()
        .map(|variant| variant.name.as_str().to_owned())
        .collect()
}

fn messages(settings: TokenStream) -> Vec<String> {
    messages_of(&field(settings))
}

#[rstest]
#[case::one(quote!(implementations = [Postgres]), vec!["Postgres"])]
#[case::several_with_a_trailing_comma(
    quote!(implementations = [Postgres, Cache<u8, u16>,]),
    vec!["Postgres", "Cache<u8, u16>"]
)]
#[case::an_entry_a_macro_passes(
    {
        let entry = through_a_macro(quote!(Cache<u8>));
        quote!(implementations = [Postgres, #entry])
    },
    vec!["Postgres", "Cache<u8>"]
)]
#[case::the_whole_list_a_macro_passes(
    {
        let whole = through_a_macro(quote!([Postgres, Sqlite]));
        quote!(implementations = #whole)
    },
    vec!["Postgres", "Sqlite"]
)]
#[case::repeated_kept_for_the_policy_to_count_once(
    quote!(implementations = [Postgres, Postgres]),
    vec!["Postgres", "Postgres"]
)]
fn a_list_in_square_brackets_is_read_as_each_type_it_holds(
    #[case] settings: TokenStream,
    #[case] expected: Vec<&str>,
) {
    assert_eq!(listed(settings), expected);
}

#[test]
fn an_empty_list_and_each_entry_that_is_no_type_are_refused_together() {
    let empty = "field 'db': implementations lists no type in its square brackets; list the types the field's factory may return, such as implementations = [Postgres, Sqlite], or remove implementations";
    assert_eq!(messages(quote!(implementations = [])), [empty]);

    assert_eq!(
        messages(quote!(implementations = [Postgres, impl Database, "Sqlite", , _])),
        [
            "field 'db': 'impl Database' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]",
            "field 'db': implementations takes types, not strings; write each unquoted, such as implementations = [Sqlite]",
            "field 'db': implementations has an entry with no type between two commas; remove the extra comma, or write the type",
            "field 'db': '_' is not a type the container can build; write each type in full, such as implementations = [Postgres, Sqlite]",
        ]
    );
}

const LIST_IN_ONE: &str = "field 'db': implementation takes one type, not a list; to list the types a factory may return, write implementations, with an s, such as implementations = [Postgres, Sqlite]";

const ONE_IN_LIST: &str = "field 'db': implementations takes its types in square brackets, such as implementations = [Postgres, Sqlite]; to name the one type the container builds, write implementation, without an s, such as implementation = Postgres";

#[rstest]
#[case::a_list_given_to_implementation(quote!(implementation = [Postgres]), vec![LIST_IN_ONE])]
#[case::one_type_given_to_implementations(quote!(implementations = Postgres), vec![ONE_IN_LIST])]
#[case::square_brackets_followed_by_more_tokens(
    quote!(implementations = [Postgres] + Send),
    vec![ONE_IN_LIST]
)]
#[case::implementations_bare(quote!(implementations), vec![ONE_IN_LIST])]
#[case::implementations_in_parentheses(quote!(implementations(Postgres)), vec![ONE_IN_LIST])]
#[case::implementations_in_square_brackets(
    quote!(implementations[Postgres, Sqlite]),
    vec![
        "field 'db': 'implementations[Postgres, Sqlite]' leaves out the equals sign before its square brackets; write implementations = [Postgres, Sqlite]",
    ]
)]
#[case::implementations_in_braces(
    quote!(implementations{Postgres}),
    vec![
        "field 'db': 'implementations{Postgres}' writes its types in braces; write them in square brackets: implementations = [Postgres]",
    ]
)]
#[case::implementations_in_empty_square_brackets(
    quote!(implementations[]),
    vec![
        "field 'db': 'implementations[]' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]",
    ]
)]
#[case::implementations_in_empty_braces(
    quote!(implementations{}),
    vec![
        "field 'db': 'implementations{}' lists no type; write the types the field's factory may return after an equals sign, such as implementations = [Postgres, Sqlite]",
    ]
)]
#[case::implementations_in_square_brackets_through_a_macro(
    {
        let grouped = through_a_macro(quote!([Postgres]));
        quote!(implementations #grouped)
    },
    vec![
        "field 'db': 'implementations[Postgres]' leaves out the equals sign before its square brackets; write implementations = [Postgres]",
    ]
)]
#[case::both_words(
    quote!(implementation = MySql, implementations = [Postgres]),
    vec![
        "field 'db': implementation and implementations are both given; keep implementation for the one type the container builds, or implementations, beside build = factory, for the types its factory may return",
    ]
)]
#[case::implementations_twice(
    quote!(implementations = [MySql], implementations = [Postgres]),
    vec![
        "field 'db': implementations is given more than once; list every type in one implementations setting",
    ]
)]
fn each_word_refuses_the_other_s_value_and_both_words_or_a_repeated_one_are_refused(
    #[case] settings: TokenStream,
    #[case] expected: Vec<&str>,
) {
    assert_eq!(messages(settings), expected);
}

const BLANK: &str = "field 'db': implementations has a quoted entry with no type in it; write each type unquoted, such as implementations = [Postgres, Sqlite]";

fn blank_through_a_macro() -> TokenStream {
    let blank = through_a_macro(quote!(""));
    quote!(implementations = [Postgres, #blank])
}

fn in_brackets(written: &str) -> String {
    format!(
        "field 'db': '{written}' holds an entry that is no type the container can build; write the types in one list in square brackets after an equals sign, such as implementations = [Postgres, Sqlite]"
    )
}

#[rstest]
#[case::empty(quote!(implementations = [Postgres, ""]), vec![BLANK.to_owned()])]
#[case::spaces(quote!(implementations = ["  "]), vec![BLANK.to_owned()])]
#[case::through_a_macro(blank_through_a_macro(), vec![BLANK.to_owned()])]
#[case::beside_an_extra_comma(
    quote!(implementations = ["", "  ", Postgres,,]),
    vec![
        BLANK.to_owned(),
        BLANK.to_owned(),
        "field 'db': implementations has an entry with no type between two commas; remove the extra comma, or write the type".to_owned(),
    ]
)]
#[case::in_one_list_in_braces(
    quote!(implementations{[Postgres, ""]}),
    vec![in_brackets("implementations{[Postgres, \"\"]}"), BLANK.to_owned()]
)]
#[case::beside_a_type_in_braces(
    quote!(implementations{Postgres, ""}),
    vec![in_brackets("implementations{Postgres, \"\"}"), BLANK.to_owned()]
)]
#[case::alone_in_square_brackets(
    quote!(implementations[""]),
    vec![in_brackets("implementations[\"\"]"), BLANK.to_owned()]
)]
fn a_quoted_blank_entry_is_told_it_holds_no_type_not_that_a_comma_is_extra(
    #[case] settings: TokenStream,
    #[case] expected: Vec<String>,
) {
    assert_eq!(messages(settings), expected);
}
