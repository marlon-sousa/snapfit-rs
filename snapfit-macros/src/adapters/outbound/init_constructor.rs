//! Adapter: the container's `new()` and its impls, or its `try_new()` and its
//! impl when it can fail, each async when the container is.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;

use super::deprecation::{assembled, container_name};
use super::expr::{ErrorTarget, Site, ValueSource, construct, local_ident};
use super::user_allows::user_allows;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Concurrency, Execution, Fallibility, FreshValues, Step};

mod concurrent;
#[cfg(test)]
mod tests;

use concurrent::concurrent_body;

pub(super) fn emit_init_impl(plan: &Plan<'_>) -> TokenStream {
    match (plan.execution, plan.fallibility) {
        (Execution::Sync, Fallibility::Infallible) => emit_sync_new_impl(plan),
        (Execution::Sync, Fallibility::Fallible) => emit_sync_try_new_impl(plan),
        (Execution::Async, Fallibility::Infallible) => emit_async_new_impl(plan),
        (Execution::Async, Fallibility::Fallible) => emit_async_try_new_impl(plan),
    }
}

fn emit_sync_new_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = container_name(plan.syntax);
    let runtime = &plan.syntax.runtime;
    let body = emit_construction_body(plan);
    let doc = format!(
        "Builds `{}` with each of its singletons, in the order their dependencies need.",
        plan.syntax.ident.unraw()
    );

    quote! {
        impl #container_ident {
            #[doc = #doc]
            pub fn new() -> Self {
                #body
            }
        }

        impl ::std::default::Default for #container_ident {
            fn default() -> Self {
                Self::new()
            }
        }

        impl #runtime::Container for #container_ident {
            fn new() -> Self {
                Self::new()
            }
        }
    }
}

/// `try_new()`, which returns the first field's error; the container has no
/// `new()`, `Default` or `Container`, which promise that building it succeeds.
fn emit_sync_try_new_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = container_name(plan.syntax);
    let runtime = &plan.syntax.runtime;
    let body = emit_construction_body(plan);
    let doc = format!(
        "Builds `{}` with each of its singletons, or returns the `snapfit::BuildError` of the first field that fails.",
        plan.syntax.ident.unraw()
    );

    quote! {
        impl #container_ident {
            #[doc = #doc]
            pub fn try_new() -> ::std::result::Result<Self, #runtime::BuildError> {
                ::std::result::Result::Ok({ #body })
            }
        }

        impl #runtime::FallibleContainer for #container_ident {
            fn try_new() -> ::std::result::Result<Self, #runtime::BuildError> {
                Self::try_new()
            }
        }
    }
}

/// The async `new()`; the container has no `Default`, which cannot be awaited.
fn emit_async_new_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = container_name(plan.syntax);
    let runtime = &plan.syntax.runtime;
    let body = match plan.concurrency {
        Concurrency::Sequential => emit_construction_body(plan),
        Concurrency::Concurrent => concurrent_body(plan),
    };
    let doc = format!(
        "Builds `{}` with each of its singletons, in the order their dependencies need, awaiting those built asynchronously.",
        plan.syntax.ident.unraw()
    );

    quote! {
        impl #container_ident {
            #[doc = #doc]
            pub async fn new() -> Self {
                #body
            }
        }

        impl #runtime::AsyncContainer for #container_ident {
            async fn new() -> Self {
                Self::new().await
            }
        }
    }
}

/// The async `try_new()`, which returns the first field's error.
fn emit_async_try_new_impl(plan: &Plan<'_>) -> TokenStream {
    let container_ident = container_name(plan.syntax);
    let runtime = &plan.syntax.runtime;
    let body = match plan.concurrency {
        Concurrency::Sequential => {
            let body = emit_construction_body(plan);
            quote!(::std::result::Result::Ok({ #body }))
        }
        Concurrency::Concurrent => concurrent_body(plan),
    };
    let doc = format!(
        "Builds `{}` with each of its singletons, awaiting those built asynchronously, or returns the `snapfit::BuildError` of the first field that fails.",
        plan.syntax.ident.unraw()
    );

    quote! {
        impl #container_ident {
            #[doc = #doc]
            pub async fn try_new() -> ::std::result::Result<Self, #runtime::BuildError> {
                #body
            }
        }

        impl #runtime::AsyncFallibleContainer for #container_ident {
            async fn try_new() -> ::std::result::Result<Self, #runtime::BuildError> {
                Self::try_new().await
            }
        }
    }
}

/// Binds every singleton in construction order, then assembles `Self`.
fn emit_construction_body(plan: &Plan<'_>) -> TokenStream {
    let site = Site {
        container: plan.syntax,
        source: ValueSource::Locals,
        errors: ErrorTarget::Boxed,
        fresh: FreshValues::OneAfterAnother,
        body: plan.execution,
    };
    let bindings = plan.singletons().map(|step| binding(step, site));
    let field_inits: Vec<_> = plan.singletons().map(field_init).collect();
    let assembled = assembled(plan, &field_inits);

    quote! {
        #(#bindings)*
        #assembled
    }
}

/// `let __snapfit_db: Arc<Database> = ...;`
fn binding(step: &Step<&FieldSyntax>, site: Site<'_>) -> TokenStream {
    let local = local_ident(&step.syntax.ident);
    let ty = &step.syntax.ty;
    let value = construct(step, site);
    let allows = user_allows(step.syntax);
    quote!(#allows let #local: #ty = #value;)
}

/// `db: __snapfit_db`
fn field_init(step: &Step<&FieldSyntax>) -> TokenStream {
    let ident = &step.syntax.ident;
    let local = local_ident(ident);
    quote!(#ident: #local)
}
