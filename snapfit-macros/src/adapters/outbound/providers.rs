//! Adapter: one provider struct per transient, which makes its values from
//! clones of the singletons it holds, and the value of a provider where it
//! is passed.

use std::rc::Rc;

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::expr::{Site, ValueSource, cloned, place};
use super::getters::private_interfaces;
use super::getters::transient_value;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Fallibility, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_providers(plan: &Plan) -> TokenStream {
    let site = Site {
        container: &plan.syntax,
        source: ValueSource::SelfFields,
    };
    let providers = plan
        .declaration_order
        .iter()
        .filter(|step| step.lifecycle.is_transient())
        .map(|step| emit_provider(step, &plan.syntax.vis, site));
    quote!(#(#providers)*)
}

/// `<Container><Field>Provider`, the field's name in PascalCase.
pub(super) fn provider_ident(container: &syn::Ident, field: &syn::Ident) -> syn::Ident {
    let field = field.unraw().to_string().to_upper_camel_case();
    format_ident!("{}{}Provider", container.unraw(), field)
}

/// `ShopCartProvider { config: <clone of config>, ... }`, holding a clone of
/// each singleton the transient's chain needs, read from `site`.
pub(super) fn provider_value(transient: &Step<FieldSyntax>, site: Site<'_>) -> TokenStream {
    let provider = provider_ident(&site.container.ident, &transient.syntax.ident);
    let fields = transient
        .held
        .iter()
        .map(|singleton| held_value(singleton, site.source));
    quote!(#provider { #(#fields),* })
}

/// `config: <clone of config>`, read from `source`.
fn held_value(singleton: &Step<FieldSyntax>, source: ValueSource) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &singleton.syntax;
    let value = cloned(ty, place(ident, source));
    quote!(#ident: #value)
}

/// `config: Arc<Config>`, private to the provider.
fn held_field(singleton: &Step<FieldSyntax>) -> TokenStream {
    let FieldSyntax { ident, ty, .. } = &singleton.syntax;
    quote!(#ident: #ty)
}

fn emit_provider(step: &Step<FieldSyntax>, vis: &syn::Visibility, site: Site<'_>) -> TokenStream {
    let ident = &step.syntax.ident;
    let container = &site.container.ident;
    let provider = provider_ident(container, ident);
    let shown = provider.to_string();
    let doc = format!(
        "Makes a new `{}` of `{}` on every call of `get`, from the singletons it holds.",
        ident.unraw(),
        container.unraw()
    );
    let get_doc = match step.value_fallibility {
        Fallibility::Infallible => format!("Builds a new `{}` for this call.", ident.unraw()),
        Fallibility::Fallible => format!(
            "Builds a new `{}` for this call, or returns the error of the first field that fails to build.",
            ident.unraw()
        ),
    };
    let fields = step.held.iter().map(Rc::as_ref).map(held_field);
    let allow = private_interfaces(step);
    let (output, body) = transient_value(step, site);

    quote! {
        #[doc = #doc]
        #[derive(::std::clone::Clone)]
        #vis struct #provider {
            #(#fields,)*
        }

        impl ::std::fmt::Debug for #provider {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_struct(#shown).finish_non_exhaustive()
            }
        }

        impl #provider {
            #[doc = #get_doc]
            #allow
            pub fn get(&self) -> #output {
                #body
            }
        }
    }
}
