//! Adapter: the container's hidden function for each field whose checks
//! name the type its call builds through it, which writes that type once.

use std::rc::Rc;

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::deprecation::container_name;
use super::expr::built_type;
use super::user_allows::user_allows;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::Step;

#[cfg(test)]
mod tests;

/// An `impl` of the container holding `__snapfit_type_<field>` for each
/// step whose checks name its built type through it, or nothing when no
/// step does.
pub(super) fn emit_hidden_functions(plan: &Plan<'_>) -> TokenStream {
    let functions: Vec<_> = plan
        .declaration_order
        .iter()
        .filter(|step| step.checks_through_hidden_function())
        .filter_map(hidden_function)
        .collect();
    if functions.is_empty() {
        return TokenStream::new();
    }
    let container = container_name(plan.syntax);
    quote! {
        impl #container {
            #(#functions)*
        }
    }
}

/// `__snapfit_type_<field>`, taking a reference to the type the step's call
/// builds and returning nothing, so that no left-out lifetime needs a name,
/// or `None` for a factory's call, which its trait types.
fn hidden_function(step: &Rc<Step<&FieldSyntax>>) -> Option<TokenStream> {
    let built_type = built_type(step)?;
    let function = hidden_function_ident(&step.syntax.ident);
    let allows = user_allows(step.syntax);
    Some(quote! {
        #[doc(hidden)]
        #allows
        fn #function(_: &#built_type) {}
    })
}

/// `__snapfit_type_<field>`, with the macro's own span, where rustc's naming
/// lints do not look.
pub(super) fn hidden_function_ident(field: &syn::Ident) -> syn::Ident {
    format_ident!("__snapfit_type_{}", field.unraw(), span = Span::call_site())
}
