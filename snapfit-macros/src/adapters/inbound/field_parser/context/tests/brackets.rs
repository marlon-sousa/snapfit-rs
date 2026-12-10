//! Tests: `context` with its type in brackets that a macro passes.

use quote::quote;

use super::messages;
use crate::test_support::through_a_macro;

#[test]
fn a_context_a_macro_passes_in_square_brackets_is_refused_as_written_by_hand() {
    let context = through_a_macro(quote!(&'static Config));
    assert_eq!(
        messages(quote!(context[#context])),
        [
            "field 'report': 'context[&'static Config]' writes its type in square brackets; write it after an equals sign: context = &'static Config"
        ]
    );
}

#[test]
fn types_a_macro_passes_in_braces_are_told_their_tuple() {
    let (disk, clock) = (
        through_a_macro(quote!(Disk)),
        through_a_macro(quote!(Clock)),
    );
    assert_eq!(
        messages(quote!(context{#disk, #clock})),
        [
            "field 'report': 'context{Disk, Clock}' writes its type in braces; write it after an equals sign: context = (Disk, Clock)"
        ]
    );
}
