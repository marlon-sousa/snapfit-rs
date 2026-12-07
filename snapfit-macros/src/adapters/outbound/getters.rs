//! Adapter: one getter per dependency, which clones a singleton or builds a
//! transient, returning the first error of a transient whose value can fail,
//! and the getter of each transient's provider.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::expr::{Site, ValueSource, cloned, construct};
use super::providers::{provider_ident, provider_value};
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
        (Lifecycle::Transient, Fallibility::Infallible) => {
            let (output, body) = transient_value(step, site);
            (
                format_ident!("get_{field}"),
                output,
                body,
                format!("Builds a new `{field}` for this call."),
            )
        }
        (Lifecycle::Transient, Fallibility::Fallible) => {
            let (output, body) = transient_value(step, site);
            (
                format_ident!("try_get_{field}"),
                output,
                body,
                format!(
                    "Builds a new `{field}` for this call, or returns the error of the first field that fails to build."
                ),
            )
        }
    };
    let allow = private_interfaces(step);
    let provider_getter = match step.lifecycle {
        Lifecycle::Singleton => TokenStream::new(),
        Lifecycle::Transient => emit_provider_getter(step, site),
    };

    quote! {
        #[doc = #doc]
        #allow
        pub fn #getter(&self) -> #output {
            #body
        }

        #provider_getter
    }
}

/// What a transient's getter and its provider's `get` return, and the body
/// that builds it: the value, or a `Result` of it when building it can fail.
pub(super) fn transient_value(
    step: &Step<FieldSyntax>,
    site: Site<'_>,
) -> (TokenStream, TokenStream) {
    let ty = &step.syntax.ty;
    let value = construct(step, site);
    match step.value_fallibility {
        Fallibility::Infallible => (quote!(#ty), value),
        Fallibility::Fallible => {
            let runtime = &site.container.runtime;
            (
                quote!(::std::result::Result<#ty, #runtime::BuildError>),
                quote!(::std::result::Result::Ok(#value)),
            )
        }
    }
}

/// `get_<field>_provider()`, a provider holding clones of the container's singletons.
fn emit_provider_getter(step: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let ident = &step.syntax.ident;
    let getter = format_ident!("get_{}_provider", ident.unraw());
    let provider = provider_ident(&site.container.ident, ident);
    let doc = format!(
        "Returns a provider that makes a new `{}` whenever it is asked.",
        ident.unraw()
    );
    let value = provider_value(step, site);
    quote! {
        #[doc = #doc]
        pub fn #getter(&self) -> #provider {
            #value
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
