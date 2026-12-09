use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::{plan_for, plan_with_settings};
use crate::test_support::pretty;

#[test]
fn a_sync_container_gets_a_documented_new_default_and_the_container_impl() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton(deps = [config])]
            db: Arc<Database>,
            #[transient(deps = [config])]
            cart: Cart,
            #[singleton]
            config: Arc<Config>,
        }
    });

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}

#[test]
fn an_async_container_gets_a_documented_async_new_and_the_async_container_impl_only() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
        }
    });

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}

#[test]
fn a_container_with_a_fallible_field_gets_a_documented_try_new_and_the_fallible_container_impl_only()
 {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton(fallible = true, build = constructor(load))]
            config: Arc<Config>,
            #[singleton(deps = [config])]
            db: Arc<Database>,
        }
    });

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}

/// An async container that can fail gets a documented async `try_new()` and
/// the `AsyncFallibleContainer` impl only.
#[test]
fn an_async_container_wraps_a_fallible_field_after_awaiting_it() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton(async = true, fallible = true, build = constructor(connect))]
            db: Database,
        }
    });

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}

/// Also shows that `concurrent_build = false` joins nothing, and the
/// documented async `new()` and `AsyncContainer` impl an async container gets.
#[test]
fn a_sequential_async_container_awaits_each_singleton_before_building_the_next() {
    let item = parse_quote! {
        struct Shop {
            #[singleton(async = true, build = constructor(connect))]
            db: Arc<Database>,
            #[singleton(deps = [db], async = true)]
            cache: Arc<Cache>,
        }
    };
    let plan = plan_with_settings(quote!(concurrent_build = false), item);

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}
