use rstest::{Context, rstest};
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

mod asynchronous;
mod context;
mod providers;
mod typed_error;

#[test]
fn no_factory_field_generates_nothing() {
    let plan = plan_for(parse_quote! {
        pub struct Shop {
            #[singleton]
            config: Arc<Config>,
        }
    });

    assert!(emit_factories(&plan).is_empty());
}

#[test]
fn the_trait_has_one_build_method_per_factory_taking_its_inputs_struct() {
    let plan = plan_for(parse_quote! {
        pub(crate) struct Shop {
            #[singleton]
            config: Arc<Config>,
            #[singleton(deps = [config], build = factory)]
            read_db: Arc<Database>,
            #[singleton(deps = [config])]
            write_db: Arc<Database>,
            #[singleton(deps = [read_db, write_db], build = factory)]
            order_store: Arc<dyn OrderStore>,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[test]
fn a_factory_without_deps_still_takes_an_empty_inputs_struct() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[singleton(build = factory)]
            clock: Clock,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[rstest]
#[case::snake_case(
    quote::format_ident!("order_store"),
    "ShopOrderStoreInputs",
    "build_order_store"
)]
#[case::raw(
    syn::Ident::new_raw("type", proc_macro2::Span::call_site()),
    "ShopTypeInputs",
    "build_type"
)]
#[case::digits(quote::format_ident!("db2_pool"), "ShopDb2PoolInputs", "build_db2_pool")]
fn generated_names_drop_the_raw_prefix_and_write_the_field_in_pascal_case(
    #[case] field: syn::Ident,
    #[case] inputs: &str,
    #[case] method: &str,
) {
    let container = quote::format_ident!("Shop");
    assert_eq!(inputs_ident(&container, &field).to_string(), inputs);
    assert_eq!(method_ident(&field).to_string(), method);
}

#[test]
fn the_factories_trait_is_named_after_the_container() {
    assert_eq!(
        trait_ident(&quote::format_ident!("Shop")).to_string(),
        "ShopFactories"
    );
}

#[rstest]
#[case::singleton(parse_quote! {
    pub struct Shop {
        #[singleton(fallible = true, build = factory)]
        gateway: Arc<dyn Gateway>,
    }
})]
#[case::transient(parse_quote! {
    pub struct Shop {
        #[transient(fallible = true, build = factory)]
        gateway: Arc<dyn Gateway>,
    }
})]
fn a_fallible_factory_returns_a_result_of_its_field_s_type_with_a_boxed_error(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_factories(&plan_for(item))));
    });
}

#[test]
fn only_an_input_of_a_dispatched_type_allows_a_more_private_implementation() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        pub struct Shop {
            #[singleton]
            config: Arc<Config>,
            #[singleton(implementation = MySql)]
            db: Arc<Db>,
            #[singleton(deps = [config, db], build = factory)]
            orders: Arc<Orders>,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[test]
fn only_the_build_method_of_a_dispatched_field_allows_a_more_private_implementation() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        pub struct Shop {
            #[singleton(build = factory, implementations = [MySql])]
            shared: Arc<Db>,
            #[singleton(build = factory)]
            owned: Db,
            #[singleton(build = factory)]
            orders: Arc<Orders>,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[test]
fn the_trait_s_doc_names_a_raw_container_without_r_hash() {
    let plan = plan_for(parse_quote! {
        pub struct r#Shop {
            #[singleton(build = factory)]
            db: Arc<Database>,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

/// `Self` in a factory's type and in its inputs' types names the container,
/// or its hidden alias when the container is deprecated, as it does in the
/// user's impl of the trait.
#[rstest]
#[case::plain(parse_quote! {
    pub struct Shop {
        #[singleton(build = factory)]
        registry: Arc<Tag<Self>>,
        #[transient(deps = [registry], build = factory)]
        tag: Tag<Self>,
    }
})]
#[case::deprecated(parse_quote! {
    #[deprecated]
    pub struct Shop {
        #[singleton(build = factory)]
        registry: Arc<Tag<Self>>,
        #[transient(deps = [registry], build = factory)]
        tag: Tag<Self>,
    }
})]
fn a_self_in_a_field_s_type_names_the_container_in_the_trait_and_the_inputs(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_factories(&plan_for(item))));
    });
}
