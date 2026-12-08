use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::compact;

fn shop() -> Plan<'static> {
    plan_for(parse_quote! {
        pub(crate) struct Shop {
            #[singleton]
            vault: Arc<Vault>,
            #[transient(deps = [vault], fallible = true, error = OpenFailed)]
            session: Session,
            #[transient(deps = [session])]
            report: Report,
            #[transient(deps = [session, report], fallible = true, error = ArchiveFull, build = factory)]
            archive: Archive,
            #[transient(deps = [vault], fallible = true)]
            monitor: Monitor,
            #[transient(deps = [session, monitor])]
            dashboard: Dashboard,
        }
    })
}

#[test]
fn a_typed_chain_gives_a_documented_enum_with_the_containers_visibility_allowing_private_interfaces_and_a_variant_per_field_in_construction_order()
 {
    let code = compact(emit_error_enums(&shop()));

    assert!(code.contains(&compact(quote! {
        #[doc = "The field whose build failed while `archive` of `Shop` was built, holding that field's own error."]
        #[derive(::std::fmt::Debug)]
        #[allow(private_interfaces)]
        pub(crate) enum ShopArchiveError {
            #[doc = "`session` failed to build, with this error."]
            Session(OpenFailed),
            #[doc = "`archive` failed to build, with this error."]
            Archive(ArchiveFull),
        }
    })));
    assert!(code.contains(&compact(quote! {
        pub(crate) enum ShopSessionError {
            #[doc = "`session` failed to build, with this error."]
            Session(OpenFailed),
        }
    })));
    assert!(code.contains(&compact(quote! {
        pub(crate) enum ShopReportError {
            #[doc = "`session` failed to build, with this error."]
            Session(OpenFailed),
        }
    })));
}

#[test]
fn a_chain_holding_a_field_that_names_no_error_and_a_singleton_give_no_enum() {
    let code = compact(emit_error_enums(&shop()));

    assert!(!code.contains("ShopDashboardError"));
    assert!(!code.contains("ShopMonitorError"));
    assert!(!code.contains("ShopVaultError"));
}

#[test]
fn the_enum_says_the_sentence_of_build_error_and_its_source_is_the_fields_own_error() {
    let code = compact(emit_error_enums(&shop()));

    assert!(code.contains(&compact(quote! {
        impl ::std::fmt::Display for ShopArchiveError {
            fn fmt(&self, __snapfit_formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                match self {
                    Self::Session(_) => __snapfit_formatter.write_str("snapfit could not build the field `session` of `Shop`"),
                    Self::Archive(_) => __snapfit_formatter.write_str("snapfit could not build the field `archive` of `Shop`"),
                }
            }
        }
    })));
    assert!(code.contains(&compact(quote! {
        match self {
            Self::Session(__snapfit_error) => ::std::option::Option::Some(Shop::__snapfit_error_source_session(__snapfit_error)),
            Self::Archive(__snapfit_error) => ::std::option::Option::Some(Shop::__snapfit_error_source_archive(__snapfit_error)),
        }
    })));
}

#[test]
fn the_enum_converts_into_a_build_error_naming_the_variants_field() {
    let code = compact(emit_error_enums(&shop()));

    assert!(code.contains(&compact(quote! {
        impl ::std::convert::From<ShopArchiveError> for ::snapfit::BuildError {
            fn from(__snapfit_error: ShopArchiveError) -> Self {
                match __snapfit_error {
                    ShopArchiveError::Session(__snapfit_error) => Shop::__snapfit_error_into_session(__snapfit_error),
                    ShopArchiveError::Archive(__snapfit_error) => Shop::__snapfit_error_into_archive(__snapfit_error),
                }
            }
        }
    })));
}

#[test]
fn each_error_type_a_field_names_is_made_a_source_and_a_build_error_by_one_function_each() {
    let code = compact(emit_error_enums(&shop()));

    assert!(code.contains(&compact(quote! {
            #[doc(hidden)]
            #[allow(dead_code, non_snake_case)]
            fn __snapfit_error_source_session(
                __snapfit_error: &OpenFailed,
            ) -> &(dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync + 'static) {
                __snapfit_error
            }
            #[doc(hidden)]
            #[allow(dead_code, non_snake_case)]
            fn __snapfit_error_into_session(__snapfit_error: OpenFailed) -> ::snapfit::BuildError {
                match ::snapfit::__private::BuildResult::into_build_result(
                    ::std::result::Result::<::std::convert::Infallible, OpenFailed>::Err(__snapfit_error),
                    "Shop",
                    "session",
                ) {
                    ::std::result::Result::Ok(__snapfit_never) => match __snapfit_never {},
                    ::std::result::Result::Err(__snapfit_error) => __snapfit_error,
                }
            }
    })));
    assert!(code.contains("implShop{#[doc(hidden)]"));
    assert_eq!(code.matches("fn__snapfit_error_source_").count(), 2);
    assert_eq!(code.matches("fn__snapfit_error_into_").count(), 2);
    assert_eq!(
        code.matches("Self::Session(__snapfit_error)=>::std::option::Option::Some(Shop::__snapfit_error_source_session(__snapfit_error)),").count(),
        3
    );
}

#[test]
fn a_container_whose_fields_name_no_error_gets_no_source_function() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[transient(fallible = true)]
            session: Session,
        }
    });

    assert!(compact(emit_error_enums(&plan)).is_empty());
}

#[test]
fn a_raw_field_and_container_are_named_without_their_prefix() {
    let plan = plan_for(parse_quote! {
        struct r#Loop {
            #[transient(fallible = true, error = Stuck)]
            r#type: Kind,
        }
    });

    let code = compact(emit_error_enums(&plan));

    assert!(code.contains("enumLoopTypeError{"));
    assert!(code.contains("Type(Stuck),"));
    assert!(code.contains("thefield`type`of`Loop`"));
}
