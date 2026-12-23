//! Adapter: what a transient's getter and its provider's `get` share, the
//! signature's parts and the body that builds one value, its fresh values
//! joined, and drained when it can fail, under `concurrent_build = true`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;

use crate::adapters::outbound::asyncness::asyncness;
use crate::adapters::outbound::captured::returned_type;
use crate::adapters::outbound::draining::{draining_ident, stop_ident};
use crate::adapters::outbound::error_enums::error_enum_ident;
use crate::adapters::outbound::expr::{ErrorTarget, Site, construct};
use crate::adapters::syntax::FieldSyntax;
use crate::domain::{Concurrency, ErrorReport, Fallibility, FreshValues, Link, Step};

/// What a transient's getter and its provider's `get` share: `async` when
/// building the value is awaited, the context parameter, the value or a
/// `Result` of it when building it can fail, the body that builds it, and
/// their doc.
pub(super) struct TransientValue {
    pub(super) asyncness: Option<syn::Token![async]>,
    pub(super) output: TokenStream,
    pub(super) body: TokenStream,
    pub(super) doc: String,
    pub(super) parameter: Option<TokenStream>,
    pub(super) unused: Option<TokenStream>,
}

pub(super) fn transient_value(
    step: &Step<&FieldSyntax>,
    site: Site<'_>,
    concurrency: Concurrency,
) -> TransientValue {
    let site = Site {
        fresh: step.fresh_values(concurrency),
        body: step.value_execution,
        ..site
    };
    let ident = &step.syntax.ident;
    let ty = returned_type(step);
    let field = ident.unraw();
    let with_context = match step.syntax.context {
        Some(_) => ", with the context it is given",
        None => "",
    };
    let parameter = step.syntax.context.as_ref().map(context_parameter);
    let unused = unused_context(step);
    let asyncness = asyncness(step.value_execution);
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
                body: fallible_body(value, &error, site),
                doc: format!(
                    "Builds a new `{field}` for this call{with_context}, or returns the error of the first field that fails to build."
                ),
                parameter,
                unused,
            }
        }
    }
}

/// `Ok(value)`, or, when the getter drains, `value` built in a block whose
/// first failure the getter's `Draining` keeps and returns once every
/// running build has finished.
fn fallible_body(value: TokenStream, error: &TokenStream, site: Site<'_>) -> TokenStream {
    match site.fresh {
        FreshValues::Drained => {
            let runtime = &site.container.runtime;
            let draining = draining_ident();
            let stop = stop_ident();
            quote! {
                let #draining = <#runtime::__private::Draining<#error> as ::std::default::Default>::default();
                let #stop = &#draining;
                let __snapfit_assembled = async { ::std::result::Result::Ok(#value) }.await;
                #draining.finish(__snapfit_assembled)
            }
        }
        FreshValues::OneAfterAnother | FreshValues::Joined => {
            quote!(::std::result::Result::Ok(#value))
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
