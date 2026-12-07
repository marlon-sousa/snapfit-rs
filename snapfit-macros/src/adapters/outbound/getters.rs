//! Adapter: one getter per dependency, which clones a singleton or builds a
//! transient, returning the first error of a transient whose value can fail.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::error_enums::error_enum_ident;
use super::expr::{ErrorTarget, Site, ValueSource, cloned, construct};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{ErrorReport, Fallibility, Lifecycle, Link, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_getters_impl(plan: &Plan) -> TokenStream {
    let container_ident = &plan.syntax.ident;
    let site = Site {
        container: &plan.syntax,
        source: ValueSource::SelfFields,
        errors: ErrorTarget::Boxed,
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
    let with_context = match &step.syntax.context {
        Some(_) => ", with the context it is given",
        None => "",
    };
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
            format!("Builds a new `{field}` for this call{with_context}."),
        ),
        (Lifecycle::Transient, Fallibility::Fallible) => {
            let error_enum = error_enum_ident(&site.container.ident, ident);
            let (errors, error) = match step.error_report {
                ErrorReport::Boxed => {
                    let runtime = &site.container.runtime;
                    (ErrorTarget::Boxed, quote!(#runtime::BuildError))
                }
                ErrorReport::Typed(_) => (ErrorTarget::Typed(&error_enum), quote!(#error_enum)),
            };
            let value = construct(step, Site { errors, ..site });
            (
                format_ident!("try_get_{field}"),
                quote!(::std::result::Result<#ty, #error>),
                quote!(::std::result::Result::Ok(#value)),
                format!(
                    "Builds a new `{field}` for this call{with_context}, or returns the error of the first field that fails to build."
                ),
            )
        }
    };
    let allow = private_interfaces(step);
    let parameter = step.syntax.context.as_ref().map(context_parameter);
    let unused = unused_context(step);

    quote! {
        #[doc = #doc]
        #allow
        pub fn #getter(&self #parameter) -> #output {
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
