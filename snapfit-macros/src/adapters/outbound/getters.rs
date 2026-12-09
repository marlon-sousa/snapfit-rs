//! Adapter: one getter per dependency, which clones a singleton or builds a
//! transient, returning the first error of a transient whose value can fail,
//! with what a transient returns, which its provider's `get` shares, and the
//! getter of each transient's provider.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::error_enums::error_enum_ident;
use super::expr::{ErrorTarget, Site, ValueSource, cloned, construct};
use super::providers::{provider_ident, provider_value};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{ErrorReport, Execution, Fallibility, Lifecycle, Link, Step};

#[cfg(test)]
mod tests;

pub(super) fn emit_getters_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = &plan.syntax.ident;
    let site = Site {
        container: plan.syntax,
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

/// A getter's signature, its body and its doc.
struct Getter {
    signature: TokenStream,
    body: TokenStream,
    doc: String,
}

fn emit_getter(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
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
                body: cloned(ty, quote!(self.#ident)),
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
            } = transient_value(step, site);
            let getter = match fallibility {
                Fallibility::Infallible => format_ident!("get_{field}"),
                Fallibility::Fallible => format_ident!("try_get_{field}"),
            };
            Getter {
                signature: quote!(#asyncness fn #getter(&self #parameter) -> #output),
                body: quote!(#unused #body),
                doc,
            }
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
        pub #signature {
            #body
        }

        #provider_getter
    }
}

/// What a transient's getter and its provider's `get` share: `async` when
/// building the value is awaited, the context parameter, the value or a
/// `Result` of it when building it can fail, the body that builds it, and
/// their doc.
pub(super) struct TransientValue {
    pub(super) asyncness: Option<TokenStream>,
    pub(super) output: TokenStream,
    pub(super) body: TokenStream,
    pub(super) doc: String,
    pub(super) parameter: Option<TokenStream>,
    pub(super) unused: Option<TokenStream>,
}

pub(super) fn transient_value(step: &Step<&FieldSyntax>, site: Site<'_>) -> TransientValue {
    let FieldSyntax { ident, ty, .. } = &step.syntax;
    let field = ident.unraw();
    let with_context = match step.syntax.context {
        Some(_) => ", with the context it is given",
        None => "",
    };
    let parameter = step.syntax.context.as_ref().map(context_parameter);
    let unused = unused_context(step);
    let asyncness = match step.value_execution {
        Execution::Async => Some(quote!(async)),
        Execution::Sync => None,
    };
    match step.value_fallibility {
        Fallibility::Infallible => TransientValue {
            asyncness,
            output: quote!(#ty),
            body: construct(step, site),
            doc: format!("Builds a new `{field}` for this call{with_context}."),
            parameter,
            unused,
        },
        Fallibility::Fallible => {
            let error_enum = error_enum_ident(&site.container.ident, ident);
            let (errors, error) = match step.error_report {
                ErrorReport::Boxed => {
                    let runtime = &site.container.runtime;
                    (ErrorTarget::Boxed, quote!(#runtime::BuildError))
                }
                ErrorReport::Typed(_) => (ErrorTarget::Typed(&error_enum), quote!(#error_enum)),
            };
            let value = construct(step, Site { errors, ..site });
            TransientValue {
                asyncness,
                output: quote!(::std::result::Result<#ty, #error>),
                body: quote!(::std::result::Result::Ok(#value)),
                doc: format!(
                    "Builds a new `{field}` for this call{with_context}, or returns the error of the first field that fails to build."
                ),
                parameter,
                unused,
            }
        }
    }
}

/// `get_<field>_provider()`, a provider holding clones of the container's singletons.
fn emit_provider_getter(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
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

/// `, context: <its type>`, after `&self`.
fn context_parameter(context: &syn::Type) -> TokenStream {
    quote!(, context: #context)
}

/// `let _ = context;` for a getter that takes a context nothing it builds
/// receives, which it drops once the value is built.
fn unused_context(step: &Step<&FieldSyntax>) -> Option<TokenStream> {
    let passed = step.call.is_factory() || step.prerequisites.iter().any(passes_context);
    (step.syntax.context.is_some() && !passed).then(|| quote!(let _ = context;))
}

fn passes_context(link: &Link<&FieldSyntax>) -> bool {
    link.delivery.is_with_context()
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
