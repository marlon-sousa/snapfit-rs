//! Adapter: the user's struct written back, without snapfit's attributes or transient fields.

use proc_macro2::TokenStream;
use quote::quote;

use super::getters::provider_getter_ident;
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, Plan};
use crate::domain::Step;

#[cfg(test)]
mod tests;

/// Keeps the attributes, docs, visibility and field order as written. A
/// transient is built on demand and needs no storage.
pub(super) fn emit_struct_definition(plan: &Plan<'_>) -> TokenStream {
    let ContainerSyntax {
        ident,
        vis,
        attrs,
        runtime,
        ..
    } = &plan.syntax;
    let fields = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_singleton())
        .map(|step| emit_field(step));
    let stored = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_singleton())
        .map(|step| &step.syntax.ident);
    let providers = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_transient())
        .map(|step| provider_getter_ident(&step.syntax.ident));

    quote! {
        #(#attrs)*
        #vis struct #ident {
            #(#fields,)*
        }

        impl #runtime::__private::Stored for #ident {
            fn stored(&self) {
                #(let _ = &self.#stored;)*
                #(let _ = Self::#providers;)*
            }
        }
    }
}

fn emit_field(step: &Step<&FieldSyntax>) -> TokenStream {
    let FieldSyntax {
        ident,
        ty,
        vis,
        attrs,
        ..
    } = &step.syntax;
    // A singleton may only feed other dependencies and never be read through
    // its getter; that is normal for a container, not dead code.
    quote!(#(#attrs)* #vis #ident: #ty)
}
