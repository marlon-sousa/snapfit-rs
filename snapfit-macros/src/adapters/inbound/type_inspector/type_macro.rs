//! Adapter: the type macros written in a type, which hide the type they
//! write. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::quote;
use syn::visit::Visit;

use super::compact_type_tokens;

/// The first type macro written anywhere in `ty`, such as `request_type!`,
/// whose type snapfit cannot see. A group a `macro_rules!` puts around a
/// `$t:ty` is not one: its type is read as written.
pub(in crate::adapters::inbound) fn type_macro_in(ty: &syn::Type) -> Option<String> {
    let mut found = TypeMacro(None);
    found.visit_type(ty);
    found.0
}

/// A type written with a type macro, compacted with each macro's `!` kept
/// beside its name, as in `&request_type!()`.
pub(in crate::adapters::inbound) fn compact_with_macros(tokens: TokenStream) -> String {
    compact_type_tokens(tokens).replace(" !", "!")
}

/// The name of the first type macro a visited type holds, with its `!`.
struct TypeMacro(Option<String>);

impl<'ast> Visit<'ast> for TypeMacro {
    fn visit_type_macro(&mut self, written: &'ast syn::TypeMacro) {
        let path = &written.mac.path;
        self.0
            .get_or_insert_with(|| compact_with_macros(quote!(#path!)));
    }
}
