//! Adapter: one provider struct per transient, which makes its values from
//! clones of the singletons it holds, and the value of a provider where it
//! is passed.

use std::rc::Rc;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::container_self::container_self;
use super::expr::{ErrorTarget, Site, ValueSource, cloned, place};
use super::getters::private_interfaces;
use super::transient_value::{TransientValue, transient_value};
use crate::adapters::syntax::located_at;
use crate::adapters::syntax::{FieldSyntax, Plan, pascal_case};
use crate::domain::{Execution, FreshValues, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_providers(plan: &Plan<'_>) -> TokenStream {
    let site = Site {
        container: plan.syntax,
        source: ValueSource::ProviderFields,
        errors: ErrorTarget::Boxed,
        fresh: FreshValues::OneAfterAnother,
        body: Execution::Sync,
    };
    let providers = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_transient())
        .map(|step| emit_provider(step, plan, site));
    quote!(#(#providers)*)
}

/// `<Container><Field>Provider`, the field's name in PascalCase, shown at
/// the container but with the macro's own span, where rustc's naming lints
/// do not look, since `Box_` makes `Box_CartProvider`.
pub(super) fn provider_ident(container: &syn::Ident, field: &syn::Ident) -> syn::Ident {
    format_ident!(
        "{}{}Provider",
        container.unraw(),
        pascal_case(field),
        span = located_at(container.span())
    )
}

/// `ShopCartProvider { config: <clone of config>, ... }`, holding a clone of
/// each singleton the transient's chain needs, read from `site`.
pub(super) fn provider_value(transient: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let provider = provider_ident(&site.container.ident, &transient.syntax.ident);
    let fields = transient
        .held
        .iter()
        .map(|singleton| held_value(singleton, site));
    quote!(#provider { #(#fields),* })
}

/// `config: <clone of config>`, read from `source`.
fn held_value(singleton: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &singleton.syntax;
    let value = cloned(ty, place(site.container, singleton.syntax, site.source));
    quote!(#ident: #value)
}

/// `config: Arc<Config>`, private to the provider.
fn held_field(singleton: &Step<&FieldSyntax>) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &singleton.syntax;
    quote!(#ident: #ty)
}

fn emit_provider(step: &Step<&FieldSyntax>, plan: &Plan<'_>, site: Site<'_>) -> TokenStream {
    let vis = &plan.syntax.vis;
    let ident = &step.syntax.ident;
    let container = &site.container.ident;
    let provider = provider_ident(container, ident);
    let shown = provider.to_string();
    let doc = format!(
        "Makes a new `{}` of `{}` on every call of `get`, from the singletons it holds.",
        ident.unraw(),
        container.unraw()
    );
    let fields = step.held.iter().map(Rc::as_ref).map(held_field);
    let fields = container_self(quote!(#(#fields,)*), container);
    let value = container_self(provider_value(step, site), container);
    let allow = private_interfaces(step);
    let TransientValue {
        asyncness,
        output,
        body,
        doc: get_doc,
        parameter,
        unused,
    } = transient_value(step, site, plan.concurrency);
    // The code of `get` names the field's type, its context's and those of
    // its chain as the user wrote them, where `Self` would name the provider.
    let output = container_self(output, container);
    let body = container_self(body, container);
    let parameter = parameter.map(|parameter| container_self(parameter, container));

    quote! {
        #[doc = #doc]
        #vis struct #provider {
            #fields
        }

        // Clones each singleton as every other place does, so that a
        // singleton that is not `Clone` is one error, at its type, where a
        // derive would add one at its name for each provider that holds it.
        impl ::std::clone::Clone for #provider {
            #[inline]
            fn clone(&self) -> #provider {
                #value
            }
        }

        impl ::std::fmt::Debug for #provider {
            fn fmt(&self, __snapfit_formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                __snapfit_formatter.debug_struct(#shown).finish_non_exhaustive()
            }
        }

        impl #provider {
            #[doc = #get_doc]
            #allow
            pub #asyncness fn get(&self #parameter) -> #output {
                #unused
                #body
            }
        }
    }
}
