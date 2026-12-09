//! Adapter: the body of an async container's `new()` or `try_new()` under
//! `concurrent_build = true`: one future per singleton, sharing each one
//! another reads, all joined. Plays the role of its parent.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;

use super::super::expr::{ErrorTarget, Site, ValueSource, cloned, construct, local_ident};
use crate::adapters::syntax::{FieldSyntax, Plan};
use crate::domain::{Fallibility, Sharing, Step};

#[cfg(test)]
mod tests;

/// Every singleton's build, joined. When one can fail, the first failure
/// stops every build that has not started, and is returned once the running
/// ones finish.
pub(super) fn concurrent_body(plan: &Plan<'_>) -> TokenStream {
    let runtime = &plan.syntax.runtime;
    let builds = plan.singletons().map(|step| build(plan, step));
    let futures = plan.singletons().map(build_ident);
    let locals = plan.singletons().map(local);
    let field_inits = plan.singletons().map(|step| field_init(plan, step));
    let draining = draining_ident();
    let stop = stop_ident();
    let joined = quote! {
        #(#builds)*
        let (#(#locals,)*) = #runtime::__private::join!(#(#futures),*);
    };
    match plan.fallibility {
        Fallibility::Infallible => quote! {
            #joined
            Self {
                #(#field_inits,)*
            }
        },
        Fallibility::Fallible => quote! {
            let #draining = #runtime::__private::Draining::<#runtime::BuildError>::default();
            let #stop = &#draining;
            #joined
            let __snapfit_assembled = async {
                ::std::result::Result::Ok(Self {
                    #(#field_inits,)*
                })
            };
            #draining.finish(__snapfit_assembled.await)
        },
    }
}

/// `let __snapfit_build_db = { ... };`: the future that awaits the
/// singletons `step` reads, then builds it, shared when another singleton
/// reads it.
fn build(plan: &Plan<'_>, step: &Step<&FieldSyntax>) -> TokenStream {
    let runtime = &plan.syntax.runtime;
    let future = build_ident(step);
    let read_futures: Vec<_> = step.read.iter().map(|read| build_ident(read)).collect();
    let read_locals = step.read.iter().map(|read| local(read));
    let awaited = match plan.fallibility {
        Fallibility::Infallible => quote!(.await),
        Fallibility::Fallible => quote!(.await?),
    };
    let built = built(plan, step);
    let body = quote! {
        async move {
            #(let #read_locals = #read_futures #awaited;)*
            #built
        }
    };
    let body = match plan.sharing(step) {
        Sharing::Shared => quote!(#runtime::__private::FutureExt::shared(#body)),
        Sharing::Alone => body,
    };
    quote! {
        let #future = {
            #(let #read_futures = ::std::clone::Clone::clone(&#read_futures);)*
            #body
        };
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
    };
    let runtime = &plan.syntax.runtime;
    let ty = &step.syntax.ty;
    let value = construct(step, site);
    let stop = stop_ident();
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
            if let ::std::option::Option::Some(__snapfit_stopped) = #stop.stopped() {
                return ::std::result::Result::Err(__snapfit_stopped);
            }
            let __snapfit_value: #ty = #value;
            ::std::result::Result::Ok(#kept)
        },
        (Fallibility::Fallible, Fallibility::Fallible) => quote! {
            if let ::std::option::Option::Some(__snapfit_stopped) = #stop.stopped() {
                return ::std::result::Result::Err(__snapfit_stopped);
            }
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
            quote!(match ::std::sync::Arc::try_unwrap(#value) {
                ::std::result::Result::Ok(__snapfit_value) => __snapfit_value,
                ::std::result::Result::Err(__snapfit_shared) => #clone,
            })
        }
        Sharing::Alone => value,
    };
    quote!(#ident: #value)
}

/// The local a singleton is bound to once built, as a sequential build binds it.
fn local(step: &Step<&FieldSyntax>) -> syn::Ident {
    local_ident(&step.syntax.ident)
}

/// The future that builds a singleton. Its name has the macro's own
/// hygiene, so that it never clashes with a local named after a field.
fn build_ident(step: &Step<&FieldSyntax>) -> syn::Ident {
    format_ident!(
        "__snapfit_build_{}",
        step.syntax.ident.unraw(),
        span = Span::mixed_site()
    )
}

/// The first failure of the build, and whether one was kept.
fn draining_ident() -> syn::Ident {
    syn::Ident::new("__snapfit_draining", Span::mixed_site())
}

/// The reference to the draining state each build moves in.
fn stop_ident() -> syn::Ident {
    syn::Ident::new("__snapfit_stop", Span::mixed_site())
}
