//! Adapter: one getter per dependency, which clones a singleton or builds a
//! transient, returning the first error of a transient whose value can fail.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::expr::{Site, ValueSource, cloned, construct};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Fallibility, Lifecycle, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_getters_impl(plan: &Plan) -> TokenStream {
    let container_ident = &plan.syntax.ident;
    let site = Site {
        container: &plan.syntax,
        source: ValueSource::SelfFields,
    };
    let getters = plan
        .declaration_order
        .iter()
        .map(|step| emit_getter(step, site));

    quote! {
        impl #container_ident {
            #(#getters)*
        }
    }
}

fn emit_getter(step: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &step.syntax;
    let field = ident.unraw();
    let (getter, output, body, doc) = match (step.lifecycle, step.value_fallibility) {
        (Lifecycle::Singleton, _) => (
            format_ident!("get_{field}"),
            quote!(#ty),
            cloned(ty, quote!(self.#ident)),
            format!("Returns a clone of `{field}`, built once with the container."),
        ),
        (Lifecycle::Transient, Fallibility::Infallible) => (
            format_ident!("get_{field}"),
            quote!(#ty),
            construct(step, site),
            format!("Builds a new `{field}` for this call."),
        ),
        (Lifecycle::Transient, Fallibility::Fallible) => {
            let runtime = &site.container.runtime;
            let value = construct(step, site);
            (
                format_ident!("try_get_{field}"),
                quote!(::std::result::Result<#ty, #runtime::BuildError>),
                quote!(::std::result::Result::Ok(#value)),
                format!(
                    "Builds a new `{field}` for this call, or returns the error of the first field that fails to build."
                ),
            )
        }
    };
    let allow = private_interfaces(step);

    quote! {
        #[doc = #doc]
        #allow
        pub fn #getter(&self) -> #output {
            #body
        }
    }
}

/// A dispatched type may hold an implementation more private than an item
/// that names it, which rustc reports at the user's own items instead.
pub(super) fn private_interfaces(step: &Step<FieldSyntax>) -> TokenStream {
    if step.dispatch.is_static() {
        quote!(#[allow(private_interfaces)])
    } else {
        TokenStream::new()
    }
}
