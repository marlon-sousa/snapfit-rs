//! Adapter: the body of an async container's `new()` or `try_new()` under
//! `concurrent_build = true`: one future per singleton, all joined, and
//! a handle on the value of each one another reads. Plays the role of its parent.

use proc_macro2::TokenStream;
use quote::quote;

use super::super::deprecation::assembled;
use super::super::draining::{draining_ident, stop_check, stop_ident};
use super::super::expr::{ErrorTarget, Site, ValueSource, cloned, construct};
use super::super::user_allows::user_allows;
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Execution, Fallibility, FreshValues, Sharing, Step};

mod joined;
#[cfg(test)]
mod tests;

use joined::{build_ident, handle_ident, joined_futures, joined_outputs, local};

/// Every singleton's build, joined. When one can fail, the first failure
/// stops every build that has not started, and is returned once the running
/// ones finish.
pub(super) fn concurrent_body(plan: &Plan<'_>) -> TokenStream {
    let runtime = &plan.syntax.runtime;
    let builds = plan.singletons().map(|step| build(plan, step));
    let futures = plan.singletons().map(|step| joined_futures(plan, step));
    let outputs = plan.singletons().map(|step| joined_outputs(plan, step));
    let field_inits: Vec<_> = plan
        .singletons()
        .map(|step| field_init(plan, step))
        .collect();
    let assembled = assembled(plan, &field_inits);
    let draining = draining_ident();
    let stop = stop_ident();
    let joined = quote! {
        #(#builds)*
        let (#(#outputs,)*) = #runtime::__private::join!(#(#futures),*);
    };
    match plan.fallibility {
        Fallibility::Infallible => quote! {
            #joined
            #assembled
        },
        Fallibility::Fallible => quote! {
            let #draining = <#runtime::__private::Draining<#runtime::BuildError> as ::std::default::Default>::default();
            let #stop = &#draining;
            #joined
            let __snapfit_assembled = async {
                ::std::result::Result::Ok(#assembled)
            };
            #draining.finish(__snapfit_assembled.await)
        },
    }
}

/// `let __snapfit_build_db = { ... };`: the future that awaits the
/// singletons `step` reads, then builds it. When another singleton reads
/// it, the future comes with a handle that gives its value, and it is the
/// handle that is shared: its type names the value alone, while sharing the
/// future would nest each build's type in those of the builds that read it,
/// as deep as the container goes. The build is boxed, or the future of
/// `new()` would hold every shared build inline, on the caller's stack.
fn build(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let runtime = &plan.syntax.runtime;
    let future = build_ident(step);
    let read_handles: Vec<_> = step.read.iter().map(|read| handle_ident(read)).collect();
    let read_locals = step.read.iter().map(|read| local(read));
    let awaited = match plan.fallibility {
        Fallibility::Infallible => quote!(.await),
        Fallibility::Fallible => quote!(.await?),
    };
    let built = built(plan, step);
    let body = quote! {
        async move {
            #(let #read_locals = #read_handles #awaited;)*
            #built
        }
    };
    let body = quote! {{
        #(let #read_handles = ::std::clone::Clone::clone(&#read_handles);)*
        #body
    }};
    let allows = user_allows(step.syntax);
    match plan.sharing(step) {
        Sharing::Shared => {
            let handle = handle_ident(step);
            quote! {
                #allows
                let (#future, #handle) = #runtime::__private::FutureExt::remote_handle(::std::boxed::Box::pin(#body));
                let #handle = #runtime::__private::FutureExt::shared(#handle);
            }
        }
        Sharing::Alone => quote!(#allows let #future = #body;),
    }
}

/// The singleton's value, kept in an `Arc` when it is shared, so that what
/// is shared is `Clone` whatever the field's type. When the container can
/// fail, a build gives back `Stopped` instead when another failed before it
/// started, or when it fails itself and keeps its failure.
fn built(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let site = Site {
        container: plan.syntax,
        source: ValueSource::Locals,
        errors: ErrorTarget::Boxed,
        fresh: FreshValues::OneAfterAnother,
        body: Execution::Async,
    };
    let runtime = &plan.syntax.runtime;
    let ty = &step.syntax.ty;
    let value = construct(step, site);
    let stop = stop_ident();
    let stop_check = stop_check();
    let kept = match plan.sharing(step) {
        Sharing::Shared => quote!(::std::sync::Arc::new(__snapfit_value)),
        Sharing::Alone => quote!(__snapfit_value),
    };
    match (plan.fallibility, step.value_fallibility) {
        (Fallibility::Infallible, _) => quote! {
            let __snapfit_value: #ty = #value;
            #kept
        },
        (Fallibility::Fallible, Fallibility::Infallible) => quote! {
            #stop_check
            let __snapfit_value: #ty = #value;
            ::std::result::Result::Ok(#kept)
        },
        (Fallibility::Fallible, Fallibility::Fallible) => quote! {
            #stop_check
            let __snapfit_building = async {
                ::std::result::Result::<#ty, #runtime::BuildError>::Ok(#value)
            };
            match __snapfit_building.await {
                ::std::result::Result::Ok(__snapfit_value) => ::std::result::Result::Ok(#kept),
                ::std::result::Result::Err(__snapfit_error) => {
                    ::std::result::Result::Err(#stop.fail(__snapfit_error))
                }
            }
        },
    }
}

/// `db: __snapfit_db`, taken out of its `Arc` when it was shared, or, when
/// the builds can fail, out of its `Result`. A shared value is the `Arc`'s
/// only owner once every build has finished; a clone, located at the field's
/// type as every clone is, stands in otherwise.
fn field_init(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let ident = &step.syntax.ident;
    let local = local(step);
    let value = match plan.fallibility {
        Fallibility::Infallible => quote!(#local),
        Fallibility::Fallible => quote!(#local?),
    };
    let value = match plan.sharing(step) {
        Sharing::Shared => {
            let clone = cloned(&step.syntax.ty, quote!(__snapfit_shared));
            let allows = user_allows(step.syntax);
            quote!(match ::std::sync::Arc::try_unwrap(#value) {
                ::std::result::Result::Ok(__snapfit_value) => __snapfit_value,
                #allows
                ::std::result::Result::Err(__snapfit_shared) => #clone,
            })
        }
        Sharing::Alone => value,
    };
    quote!(#ident: #value)
}
