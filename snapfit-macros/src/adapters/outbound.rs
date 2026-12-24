//! Adapter: writes a construction plan or a dispatched trait's plan, or the
//! problems found, as Rust tokens through quote.

mod asyncness;
mod captured;
mod container_self;
mod deprecation;
mod diagnostics;
mod dispatch_impls;
mod dispatched_types;
mod draining;
mod empty_generics;
mod error_enums;
mod expr;
mod factories;
mod getters;
mod hidden_functions;
mod init_constructor;
mod providers;
mod spanned;
mod struct_def;
mod trait_def;
mod transient_value;
mod user_allows;
mod uses;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;

use proc_macro2::TokenStream;
use quote::quote;

use crate::adapters::syntax::Plan;

pub(crate) use diagnostics::{Origins, TraitOrigins, fallback_struct};
pub(crate) use dispatch_impls::emit_dispatch_impls;
pub(crate) use dispatched_types::emit_fallback_aliases;
pub(crate) use trait_def::emit_trait_definition;
use user_allows::under_container_allows;

/// `#[container]` rewrites the struct, declares the types it dispatches
/// statically, and adds its impls, each under the allows the user
/// writes on the container.
pub(crate) fn emit_container(plan: &Plan<'_>) -> TokenStream {
    let allowed = |items| under_container_allows(&plan.syntax.attrs, items);
    let struct_def = struct_def::emit_struct_definition(plan);
    let uses = allowed(uses::emit_uses(plan));
    let dispatched_types = dispatched_types::emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    );
    let impls = allowed(emit_impls(plan));

    quote! {
        #struct_def
        #uses
        #dispatched_types
        #impls
    }
}

/// The constructor, the `Default` and `Container` impls, the getters, the
/// hidden functions that type transients, the factories trait with its
/// inputs structs, the error enums and the providers.
fn emit_impls(plan: &Plan<'_>) -> TokenStream {
    let init_impl = init_constructor::emit_init_impl(plan);
    let getters = getters::emit_getters_impl(plan);
    let hidden_functions = hidden_functions::emit_hidden_functions(plan);
    let factories = factories::emit_factories(plan);
    let error_enums = error_enums::emit_error_enums(plan);
    let providers = providers::emit_providers(plan);

    quote! {
        #init_impl
        #getters
        #hidden_functions
        #factories
        #error_enums
        #providers
    }
}
