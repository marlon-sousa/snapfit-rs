use quote::quote;
use syn::parse_quote;

use super::super::emit_init_impl;
use crate::adapters::outbound::test_support::plan_with_settings;
use crate::test_support::pretty;

/// `config`, then `db` and `cache`, which each read `config`, then
/// `service`, which reads both; `cache` can fail when `fallible` says so.
fn shop(fallible: bool) -> proc_macro2::TokenStream {
    let item = parse_quote! {
        struct Shop {
            #[singleton]
            config: Arc<Config>,
            #[singleton(deps = [config], async = true, build = constructor(connect))]
            db: Arc<Database>,
            #[singleton(deps = [config], async = true, fallible = #fallible)]
            cache: Arc<Cache>,
            #[singleton(deps = [db, cache])]
            service: Arc<Service>,
        }
    };
    let plan = plan_with_settings(quote!(concurrent_build = true), item);
    emit_init_impl(&plan)
}

/// Also shows that a singleton another reads is shared, kept in an `Arc`
/// while it is, and taken out of it, or cloned at its field's type, once
/// every build has finished, while `service`, which no other reads, is
/// neither; that each build awaits only what it reads; and that a
/// container that cannot fail keeps no failure.
#[test]
fn an_infallible_container_builds_each_singleton_as_a_future_and_joins_them_all() {
    insta::assert_snapshot!(pretty(shop(false)));
}

/// Also shows that a build checks, before building, that no other has
/// failed, that a fallible field runs its own build in
/// `__snapfit_building` and hands its failure to `Draining::fail`, and that
/// the assembled container goes through `finish`.
#[test]
fn a_fallible_container_stops_builds_after_the_first_failure_and_returns_it() {
    insta::assert_snapshot!(pretty(shop(true)));
}

/// A concurrent build, which cannot fail, assembles the container from the
/// joined builds under the deprecated singleton's allow alone.
#[test]
fn a_deprecated_singleton_is_assembled_under_an_allow_of_its_own_in_a_concurrent_build() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            pub struct Yard {
                #[singleton(build = constructor(fetched), async = true)]
                #[deprecated = "use the cart"]
                config: Arc<Config>,
                #[singleton(deps = [config], build = constructor(later), async = true)]
                cart: Arc<Cart>,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_init_impl(&plan)));
}
