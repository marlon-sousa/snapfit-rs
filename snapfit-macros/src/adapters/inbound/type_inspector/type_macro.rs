//! Adapter: the type macros written in a type, which hide the type they
//! write. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::quote;
use syn::visit::Visit;

use super::compact_type_tokens;
use crate::domain::TypeSpelling;

/// The first type macro written anywhere in `ty`, such as `request_type!`,
/// whose type snapfit cannot see. A group a `macro_rules!` puts around a
/// `$t:ty` is not one: its type is read as written.
pub(in crate::adapters::inbound) fn type_macro_in(ty: &syn::Type) -> Option<String> {
    let mut found = FirstTypeMacro(None);
    found.visit_type(ty);
    found.0
}

/// Whether `ty` holds a type macro, which every copy of it expands again.
pub(in crate::adapters::inbound) fn type_spelling(ty: &syn::Type) -> TypeSpelling {
    type_macro_in(ty).map_or(TypeSpelling::Written, |_| TypeSpelling::ThroughMacro)
}

/// A type written with a type macro, compacted with each macro call's `!`
/// joined to its name and its delimiter, as in `&request_type!()`, `m![]`
/// or `m!{}`; the never type of `-> !` is left as written.
pub(in crate::adapters::inbound) fn compact_with_macros(tokens: TokenStream) -> String {
    MACRO_CALLS
        .iter()
        .fold(compact_type_tokens(tokens), join_macro_call)
}

/// How each macro call, and the empty braces of one, reads once its
/// type's tokens are compacted, and how it is written by hand.
const MACRO_CALLS: [(&str, &str); 4] =
    [(" !(", "!("), (" ! [", "!["), (" ! {", "!{"), ("{ }", "{}")];

fn join_macro_call(text: String, (compacted, by_hand): &(&str, &str)) -> String {
    text.replace(compacted, by_hand)
}

/// The name of the first type macro a visited type holds, with its `!`.
struct FirstTypeMacro(Option<String>);

impl<'ast> Visit<'ast> for FirstTypeMacro {
    fn visit_type_macro(&mut self, written: &'ast syn::TypeMacro) {
        let path = &written.mac.path;
        self.0
            .get_or_insert_with(|| format!("{}!", compact_type_tokens(quote!(#path))));
    }
}
