//! Adapter: the user's struct written back, without snapfit's attributes or transient fields.

use proc_macro2::TokenStream;
use quote::quote;

use super::deprecation::{container_name, deprecated_alias, named, stored};
use super::empty_generics::empty_generics;
use super::getters::{provider_getter_ident, transient_getter_ident};
use crate::adapters::syntax::{ContainerSyntax, FieldSyntax, Plan};
use crate::domain::{Fallibility, Step};

#[cfg(test)]
mod tests;

/// Keeps the attributes, docs, visibility and field order as written. A
/// transient is built on demand and needs no storage. Then the container's
/// hidden `Stored` impl, which reads each singleton it stores and names each
/// transient's getter and each provider's getter, and a `const` naming its
/// constructor, so that a singleton only a getter nobody calls reads, a
/// provider nobody asks for, or the types only an unused container builds,
/// are not reported as dead code, with no `allow(dead_code)`, which a
/// crate's `forbid(dead_code)` refuses.
pub(super) fn emit_struct_definition(plan: &Plan<'_>) -> TokenStream {
    let ContainerSyntax {
        ident,
        vis,
        attrs,
        runtime,
        ..
    } = &plan.syntax;
    let singletons: Vec<_> = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_singleton())
        .collect();
    let fields = singletons.iter().map(|step| emit_field(step));
    let stored = singletons
        .iter()
        .map(|step| stored(plan.syntax, step.syntax));
    let transients: Vec<_> = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_transient())
        .collect();
    let getters = transients.iter().map(|step| named_getter(step));
    let providers = transients.iter().map(|step| named_provider_getter(step));
    let alias = deprecated_alias(plan.syntax);
    let name = container_name(plan.syntax);
    let no_generics = empty_generics(ident);
    let constructor = match plan.fallibility {
        Fallibility::Infallible => quote!(new),
        Fallibility::Fallible => quote!(try_new),
    };

    quote! {
        #(#attrs)*
        #vis struct #ident #no_generics {
            #(#fields,)*
        }

        #alias

        #[doc(hidden)]
        impl #runtime::__private::Stored for #name {
            fn stored(&self) {
                #(#stored)*
                #(#getters)*
                #(#providers)*
            }
        }

        const _: () = {
            let _ = #name::#constructor;
        };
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

fn named_getter(transient: &Step<&FieldSyntax>) -> TokenStream {
    let FieldSyntax { ident, .. } = &transient.syntax;
    let getter = transient_getter_ident(ident, transient.value_fallibility);
    named(&getter, transient.syntax)
}

fn named_provider_getter(transient: &Step<&FieldSyntax>) -> TokenStream {
    let getter = provider_getter_ident(&transient.syntax.ident);
    named(&getter, transient.syntax)
}
