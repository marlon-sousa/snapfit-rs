//! Adapter: one getter per dependency, which clones a singleton or builds a transient.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::expr::{Site, ValueSource, cloned, construct};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Link, Step};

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
    let getter = format_ident!("get_{}", ident.unraw());
    let (body, doc) = if step.lifecycle.is_singleton() {
        let doc = format!(
            "Returns a clone of `{}`, built once with the container.",
            ident.unraw()
        );
        (cloned(ty, quote!(self.#ident)), doc)
    } else {
        let doc = match &step.syntax.context {
            Some(_) => format!(
                "Builds a new `{}` for this call, with the context it is given.",
                ident.unraw()
            ),
            None => format!("Builds a new `{}` for this call.", ident.unraw()),
        };
        (construct(step, site), doc)
    };
    let allow = private_interfaces(step);
    let parameter = step.syntax.context.as_ref().map(context_parameter);
    let unused = unused_context(step);

    quote! {
        #[doc = #doc]
        #allow
        pub fn #getter(&self #parameter) -> #ty {
            #unused
            #body
        }
    }
}

/// `, context: <its type>`, after `&self`.
fn context_parameter(context: &syn::Type) -> TokenStream {
    quote!(, context: #context)
}

/// `let _ = context;` for a getter that takes a context nothing it builds
/// receives, which it drops once the value is built.
fn unused_context(step: &Step<FieldSyntax>) -> Option<TokenStream> {
    let passed = step.call.is_factory() || step.prerequisites.iter().any(passes_context);
    (step.syntax.context.is_some() && !passed).then(|| quote!(let _ = context;))
}

fn passes_context(link: &Link<FieldSyntax>) -> bool {
    link.delivery.is_with_context()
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
