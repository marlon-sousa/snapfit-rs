//! Adapter: the call of a type's builder, one setter per prerequisite.
//! Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::quote_spanned;

use super::constructor::function_ident;
use crate::adapters::syntax::{FieldSyntax, located_at};
use crate::domain::BuilderMethods;

/// `<T>::builder().disk(...).memory(...).build()`, each name shown inside the
/// attribute: a setter's label and the start and finish of `builder(...)` are
/// the user's own tokens, and a `deps` entry without a label, and the
/// `builder` word for a start or finish left out, lend their place to a name
/// of the macro's own. The chain
/// itself is spanned at the finish, where a typestate builder reports a
/// setter left out. The start's call is located at the start, so that
/// rustc reports a start that takes arguments there, and rustc 1.97
/// suggests no edit inside the attribute, though rustc 1.85 still may.
pub(super) fn builder_call(
    target: &syn::Type,
    methods: &BuilderMethods,
    field: &FieldSyntax,
    args: impl Iterator<Item = TokenStream>,
) -> TokenStream {
    let (start, finish) = match &field.builder {
        Some(builder) => (builder.start.clone(), builder.finish.clone()),
        None => (
            function_ident(&methods.start),
            function_ident(&methods.finish),
        ),
    };
    let setters = &field.setters;
    let started = quote_spanned!(located_at(start.span())=> <#target>::#start());
    quote_spanned!(finish.span()=> (#started)#(.#setters(#args))*.#finish())
}
