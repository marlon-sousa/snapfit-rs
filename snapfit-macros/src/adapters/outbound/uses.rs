//! Adapter: the hidden items that use what the container holds and builds, so
//! that rustc reports none of it as dead code.

use proc_macro2::TokenStream;
use quote::quote;

use super::deprecation::{container_name, deprecated_alias, named, stored};
use super::getters::{provider_getter_ident, transient_getter_ident};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Fallibility, Step};

#[cfg(test)]
mod tests;

/// The hidden alias of a deprecated container, then the container's hidden
/// `Stored` impl, which reads each singleton it stores and names each
/// transient's getter and each provider's getter, and a `const` naming its
/// constructor, so that a singleton only a getter nobody calls reads, a
/// provider nobody asks for, or the types only an unused container builds,
/// are not reported as dead code, with no `allow(dead_code)`, which a
/// crate's `forbid(dead_code)` refuses.
pub(super) fn emit_uses(plan: &Plan<'_>) -> TokenStream {
    let runtime = &plan.syntax.runtime;
    let stored = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_singleton())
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
    let constructor = match plan.fallibility {
        Fallibility::Infallible => quote!(new),
        Fallibility::Fallible => quote!(try_new),
    };

    quote! {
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

fn named_getter(transient: &Step<&FieldSyntax>) -> TokenStream {
    let FieldSyntax { ident, .. } = &transient.syntax;
    let getter = transient_getter_ident(ident, transient.value_fallibility);
    named(&getter, transient.syntax)
}

fn named_provider_getter(transient: &Step<&FieldSyntax>) -> TokenStream {
    let getter = provider_getter_ident(&transient.syntax.ident);
    named(&getter, transient.syntax)
}
