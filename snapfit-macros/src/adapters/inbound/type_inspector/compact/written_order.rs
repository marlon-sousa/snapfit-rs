//! Adapter: a syn node with the arguments of every `<...>` kept in the
//! order the user wrote them. Plays the role of its parent.

use syn::visit_mut::{self, VisitMut};

/// Rewrites each lifetime among generic arguments as its own tokens, which
/// syn prints in their place: syn, at 2.0.119 and 3.0.10, prints the
/// lifetimes of `<...>` before every other argument, so that `Foo<u8, 'b>`
/// would read `Foo<'b, u8,>`.
pub(super) struct InWrittenOrder;

impl VisitMut for InWrittenOrder {
    fn visit_generic_argument_mut(&mut self, argument: &mut syn::GenericArgument) {
        if let syn::GenericArgument::Lifetime(lifetime) = argument {
            *argument = syn::GenericArgument::Type(syn::Type::Verbatim(quote::quote!(#lifetime)));
        }
        visit_mut::visit_generic_argument_mut(self, argument);
    }
}
