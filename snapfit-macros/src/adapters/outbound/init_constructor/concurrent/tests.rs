use quote::quote;
use syn::parse_quote;

use super::super::emit_init_impl;
use crate::adapters::outbound::test_support::plan_with_settings;
use crate::test_support::compact;

/// `config`, then `db` and `cache`, which each read `config`, then
/// `service`, which reads both; `cache` can fail when `fallible` says so.
fn shop(fallible: bool) -> String {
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
    compact(emit_init_impl(&plan))
}

#[test]
fn a_singleton_another_reads_is_shared_and_the_others_are_not() {
    let code = shop(false);

    assert!(
        code.contains(
            "let__snapfit_build_config={::snapfit::__private::FutureExt::shared(asyncmove{"
        )
    );
    assert!(code.contains("let__snapfit_build_db={let__snapfit_build_config=::std::clone::Clone::clone(&__snapfit_build_config);::snapfit::__private::FutureExt::shared(asyncmove{let__snapfit_config=__snapfit_build_config.await;"));
    assert!(code.contains("let__snapfit_build_service={let__snapfit_build_db=::std::clone::Clone::clone(&__snapfit_build_db);let__snapfit_build_cache=::std::clone::Clone::clone(&__snapfit_build_cache);asyncmove{let__snapfit_db=__snapfit_build_db.await;let__snapfit_cache=__snapfit_build_cache.await;"));
}

#[test]
fn an_infallible_container_joins_every_build_and_keeps_no_failure() {
    let code = shop(false);

    assert!(code.contains(&compact(quote! {
        let (__snapfit_config, __snapfit_db, __snapfit_cache, __snapfit_service,) =
            ::snapfit::__private::join!(__snapfit_build_config, __snapfit_build_db, __snapfit_build_cache, __snapfit_build_service);
    })));
    assert!(code.contains(&compact(quote! {
        db: match ::std::sync::Arc::try_unwrap(__snapfit_db) {
            ::std::result::Result::Ok(__snapfit_value) => __snapfit_value,
            ::std::result::Result::Err(__snapfit_shared) => <Arc<Database> as ::std::clone::Clone>::clone(&__snapfit_shared),
        },
        cache:
    })));
    assert!(code.contains("service:__snapfit_service,}"));
    assert!(!code.contains("Draining"));
}

#[test]
fn a_shared_singleton_is_kept_in_an_arc_so_that_any_value_can_be_shared() {
    let code = shop(false);

    assert!(code.contains(&compact(quote! {
        let __snapfit_value: Arc<Database> = ::std::sync::Arc::new(<Database>::connect(<Arc<Config> as ::std::clone::Clone>::clone(&__snapfit_config)).await);
        ::std::sync::Arc::new(__snapfit_value)
    })));
}

#[test]
fn a_fallible_container_stops_builds_after_the_first_failure_and_returns_it() {
    let code = shop(true);

    assert!(code.contains(&compact(quote! {
        let __snapfit_draining = ::snapfit::__private::Draining::<::snapfit::BuildError>::default();
        let __snapfit_stop = &__snapfit_draining;
    })));
    assert!(code.contains(&compact(quote! {
        let __snapfit_db = __snapfit_build_db.await?;
        let __snapfit_cache = __snapfit_build_cache.await?;
        if let ::std::option::Option::Some(__snapfit_stopped) = __snapfit_stop.stopped() {
            return ::std::result::Result::Err(__snapfit_stopped);
        }
    })));
    assert!(code.contains(&compact(quote! {
        ::std::result::Result::Err(__snapfit_error) => {
            ::std::result::Result::Err(__snapfit_stop.fail(__snapfit_error))
        }
    })));
    assert!(code.contains("service:__snapfit_service?,}"));
    assert!(code.contains(&compact(quote! {
        __snapfit_draining.finish(__snapfit_assembled.await)
    })));
}

#[test]
fn a_sequential_async_container_builds_one_singleton_after_another() {
    let item = parse_quote! {
        struct Shop {
            #[singleton(async = true)]
            db: Arc<Database>,
        }
    };
    let plan = plan_with_settings(quote!(concurrent_build = false), item);

    let code = compact(emit_init_impl(&plan));

    assert!(
        code.contains(
            "let__snapfit_db:Arc<Database>=::std::sync::Arc::new(<Database>::new().await);"
        )
    );
    assert!(!code.contains("join!"));
}

#[test]
fn a_fallible_field_in_a_fallible_container_keeps_its_own_failure() {
    let code = shop(true);

    let stop_check = compact(quote! {
        if let ::std::option::Option::Some(__snapfit_stopped) = __snapfit_stop.stopped() {
            return ::std::result::Result::Err(__snapfit_stopped);
        }
    });
    assert!(code.contains(&format!(
        "{stop_check}let__snapfit_building=async{{::std::result::Result::<Arc<Cache>,::snapfit::BuildError>::Ok("
    )));
    assert!(code.contains(&compact(quote! {
        match __snapfit_building.await {
            ::std::result::Result::Ok(__snapfit_value) => ::std::result::Result::Ok(::std::sync::Arc::new(__snapfit_value)),
            ::std::result::Result::Err(__snapfit_error) => {
                ::std::result::Result::Err(__snapfit_stop.fail(__snapfit_error))
            }
        }
    })));
    assert_eq!(code.matches("let__snapfit_building=").count(), 1);
}
