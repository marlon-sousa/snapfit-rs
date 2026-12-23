//! Adapter: one getter per dependency, which clones a singleton or builds a
//! transient, returning the first error of a transient whose value can fail,
//! with what a transient returns, which its provider's `get` shares, and the
//! getter of each transient's provider, each deprecated when its field is.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::deprecation::{container_name, getter_deprecations};
use super::expr::{ErrorTarget, Site, ValueSource, cloned, place};
use super::providers::{provider_ident, provider_value};
use super::transient_value::{TransientValue, transient_value};
use super::user_allows::user_allows;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Concurrency, Execution, Fallibility, FreshValues, Lifecycle, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_getters_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = container_name(plan.syntax);
    let site = Site {
        container: plan.syntax,
        source: ValueSource::ContainerFields,
        errors: ErrorTarget::Boxed,
        fresh: FreshValues::OneAfterAnother,
        body: Execution::Sync,
    };
    let getters = plan
        .declaration_order
        .iter()
        .map(|step| emit_getter(step, site, plan.concurrency));

    quote! {
        impl #container_ident {
            #(#getters)*
        }
    }
}

/// A getter's signature, its body and its doc.
struct Getter {
    signature: TokenStream,
    body: TokenStream,
    doc: String,
}

fn emit_getter(step: &Step<&FieldSyntax>, site: Site<'_>, concurrency: Concurrency) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &step.syntax;
    let field = ident.unraw();
    let Getter {
        signature,
        body,
        doc,
    } = match (step.lifecycle, step.value_fallibility) {
        (Lifecycle::Singleton, _) => {
            let getter = format_ident!("get_{field}");
            Getter {
                signature: quote!(fn #getter(&self) -> #ty),
                body: cloned(ty, place(site.container, step.syntax, site.source)),
                doc: format!("Returns a clone of `{field}`, built once with the container."),
            }
        }
        (Lifecycle::Transient, fallibility) => {
            let TransientValue {
                asyncness,
                output,
                body,
                doc,
                parameter,
                unused,
            } = transient_value(step, site, concurrency);
            let getter = transient_getter_ident(ident, fallibility);
            Getter {
                signature: quote!(#asyncness fn #getter(&self #parameter) -> #output),
                body: quote!(#unused #body),
                doc,
            }
        }
    };
    let deprecations = getter_deprecations(step.syntax);
    let allows = user_allows(step.syntax);
    let allow = private_interfaces(step);
    let provider_getter = match step.lifecycle {
        Lifecycle::Singleton => TokenStream::new(),
        Lifecycle::Transient => emit_provider_getter(step, site),
    };

    quote! {
        #[doc = #doc]
        #deprecations
        #allows
        #allow
        pub #signature {
            #body
        }

        #provider_getter
    }
}

/// `get_<field>_provider()`, a provider holding clones of the container's singletons.
fn emit_provider_getter(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let ident = &step.syntax.ident;
    let getter = provider_getter_ident(ident);
    let provider = provider_ident(&site.container.ident, ident);
    let doc = format!(
        "Returns a provider that makes a new `{}` whenever it is asked.",
        ident.unraw()
    );
    let deprecations = getter_deprecations(step.syntax);
    let value = provider_value(step, site);
    quote! {
        #[doc = #doc]
        #deprecations
        pub fn #getter(&self) -> #provider {
            #value
        }
    }
}

/// `get_<field>`, or `try_get_<field>` when the transient can fail.
pub(super) fn transient_getter_ident(field: &syn::Ident, fallibility: Fallibility) -> syn::Ident {
    let field = field.unraw();
    match fallibility {
        Fallibility::Infallible => format_ident!("get_{field}"),
        Fallibility::Fallible => format_ident!("try_get_{field}"),
    }
}

/// `get_<field>_provider`, at the macro's own span, where rustc's naming
/// lints do not look.
pub(super) fn provider_getter_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("get_{}_provider", field.unraw(), span = Span::call_site())
}

/// A dispatched type may hold an implementation more private than an item
/// that names it, which rustc reports at the user's own items instead.
pub(super) fn private_interfaces(step: &Step<&FieldSyntax>) -> TokenStream {
    if step.dispatch.is_static() {
        quote!(#[allow(private_interfaces)])
    } else {
        TokenStream::new()
    }
}
