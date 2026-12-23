//! Adapter: the user's struct written back, without snapfit's attributes or
//! transient fields.

use proc_macro2::TokenStream;
use quote::quote;

use super::empty_generics::empty_generics;
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, Plan};
use crate::domain::Step;

#[cfg(test)]
mod tests;

/// Keeps the attributes, docs, visibility and field order as written. A
/// transient is built on demand and needs no storage.
pub(super) fn emit_struct_definition(plan: &Plan<'_>) -> TokenStream {
    let ContainerSyntax {
        ident, vis, attrs, ..
    } = &plan.syntax;
    let fields = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_singleton())
        .map(|step| emit_field(step));
    let no_generics = empty_generics(ident);

    quote! {
        #(#attrs)*
        #vis struct #ident #no_generics {
            #(#fields,)*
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
    quote!(#(#attrs)* #vis #ident: #ty)
}
