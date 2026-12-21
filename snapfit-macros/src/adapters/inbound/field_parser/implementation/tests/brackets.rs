//! Tests: `implementation` with its type in brackets right after the word.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{messages, needs_a_type};
use crate::test_support::through_a_macro;

#[rstest]
#[case::in_square_brackets(
    quote!(implementation[DiskReader]),
    "field 'reader': 'implementation[DiskReader]' writes its type in square brackets; write it after an equals sign: implementation = DiskReader".to_owned()
)]
#[case::in_braces(
    quote!(implementation{DiskReader}),
    "field 'reader': 'implementation{DiskReader}' writes its type in braces; write it after an equals sign: implementation = DiskReader".to_owned()
)]
#[case::two_types_in_braces(
    quote!(implementation{DiskReader, MemoryReader}),
    "field 'reader': 'implementation{DiskReader, MemoryReader}' names several types in braces, and implementation takes one; to list the types a factory may return, write implementations = [DiskReader, MemoryReader]".to_owned()
)]
#[case::two_types_in_parentheses(
    quote!(implementation(DiskReader, MemoryReader)),
    "field 'reader': 'implementation(DiskReader, MemoryReader)' names several types in parentheses, and implementation takes one; to list the types a factory may return, write implementations = [DiskReader, MemoryReader]".to_owned()
)]
#[case::one_type_before_a_trailing_comma(
    quote!(implementation{DiskReader,}),
    "field 'reader': 'implementation{DiskReader,}' writes its type in braces; write it after an equals sign: implementation = DiskReader".to_owned()
)]
#[case::empty_square_brackets(quote!(implementation[]), needs_a_type())]
#[case::empty_braces(quote!(implementation{}), needs_a_type())]
#[case::in_parentheses_through_a_macro(
    {
        let grouped = through_a_macro(quote!((DiskReader)));
        quote!(implementation #grouped)
    },
    "field 'reader': 'implementation(DiskReader)' writes its type in parentheses; write it after an equals sign: implementation = DiskReader".to_owned()
)]
#[case::in_square_brackets_through_a_macro(
    {
        let grouped = through_a_macro(quote!([DiskReader]));
        quote!(implementation #grouped)
    },
    "field 'reader': 'implementation[DiskReader]' writes its type in square brackets; write it after an equals sign: implementation = DiskReader".to_owned()
)]
fn an_implementation_in_brackets_is_refused_naming_the_brackets_written(
    #[case] settings: TokenStream,
    #[case] expected: String,
) {
    assert_eq!(messages(settings), [expected]);
}

#[test]
fn a_type_the_container_cannot_build_in_brackets_is_refused_as_after_an_equals_sign() {
    assert_eq!(
        messages(quote!(implementation[dyn Reader])),
        [
            "field 'reader': 'implementation[dyn Reader]' writes its type in square brackets; write its type after an equals sign, such as implementation = StripeGateway",
            "field 'reader': 'dyn Reader' is not a type the container can build; write the type in full, such as implementation = StripeGateway",
        ]
    );
}

#[test]
fn implementation_repeated_in_other_brackets_is_refused_for_each_copy_and_as_given_twice() {
    let errors = messages(quote!(
        implementation[DiskReader],
        implementation { DiskReader }
    ));

    assert_eq!(
        errors,
        [
            "field 'reader': 'implementation[DiskReader]' writes its type in square brackets; write it after an equals sign: implementation = DiskReader",
            "field 'reader': 'implementation{DiskReader}' writes its type in braces; write it after an equals sign: implementation = DiskReader",
            "field 'reader': implementation is given more than once; give the field one type to build",
        ]
    );
}

#[test]
fn implementations_repeated_in_other_brackets_is_refused_for_each_copy_and_as_given_twice() {
    assert_eq!(
        messages(quote!(
            implementations[Postgres],
            implementations { Postgres }
        )),
        [
            "field 'reader': 'implementations[Postgres]' leaves out the equals sign before its square brackets; write implementations = [Postgres]",
            "field 'reader': 'implementations{Postgres}' writes its types in braces; write them in square brackets: implementations = [Postgres]",
            "field 'reader': implementations is given more than once; list every type in one implementations setting",
        ]
    );
}

#[test]
fn implementations_in_brackets_holding_types_a_macro_passes_are_refused_as_written_by_hand() {
    let (disk, memory) = (
        through_a_macro(quote!(Disk)),
        through_a_macro(quote!(Memory)),
    );
    assert_eq!(
        messages(quote!(build = factory, implementations[#disk, #memory])),
        [
            "field 'reader': 'implementations[Disk, Memory]' leaves out the equals sign before its square brackets; write implementations = [Disk, Memory]"
        ]
    );
}
