use rstest::{Context, rstest};
use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

fn shop() -> syn::ItemStruct {
    parse_quote! {
        #[static_dispatch_for(Database as Db)]
        #[static_dispatch_for(Store<Order> as Orders)]
        #[extend_static_dispatch(Db, [Mock, MySql])]
        pub(crate) struct Shop {
            #[singleton(implementation = MySql)]
            orders_db: Arc<Db>,
            #[singleton(implementation = Cache<Order>)]
            orders: Arc<Orders>,
            #[singleton(build = factory, implementations = [Sqlite, MySql])]
            reports_db: Arc<Db>,
        }
    }
}

#[test]
fn each_alias_is_documented_and_nests_its_implementations_once_with_the_container_s_visibility() {
    let plan = plan_for(shop());
    let mut fallbacks: Vec<_> = plan
        .dispatched_types
        .into_iter()
        .map(DispatchedTypeFallback::Planned)
        .collect();
    // A type that holds no implementation stands for unit.
    let unplanned = DispatchSyntax {
        trait_path: parse_quote!(Clock),
        name: parse_quote!(Clocks),
    };
    fallbacks.push(DispatchedTypeFallback::Unplanned(unplanned));

    let tokens = emit_fallback_aliases(&shop(), &fallbacks, &plan.syntax.runtime);

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn the_dispatched_type_and_each_implementation_are_checked_against_the_trait_in_words() {
    let plan = plan_for(shop());

    let tokens = emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    );

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn each_other_spelling_of_an_implementation_is_checked_to_be_the_type_held() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        #[extend_static_dispatch(Db, [self::MySql, Mock])]
        struct Shop {
            #[singleton(implementation = MySql)]
            orders_db: Arc<Db>,
        }
    });

    let tokens = emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    );

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn an_alias_s_doc_names_a_raw_trait_and_alias_without_r_hash() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(r#Database as r#Db)]
        struct Shop {
            #[singleton(implementation = MySql)]
            orders_db: Arc<r#Db>,
        }
    });

    let tokens = emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    );

    insta::assert_snapshot!(pretty(tokens));
}

/// An implementation's `Self`, and a `Self` among the trait's arguments,
/// name the container in the alias and in the checks, which are written
/// outside the container's `impl`: through its
/// hidden alias when it is deprecated, and, in the fallback of a refused
/// container, which has no hidden alias, under an allow of `deprecated`.
#[rstest]
#[case::plain(parse_quote! {
    #[static_dispatch_for(Database<Self> as Db)]
    struct Shop {
        #[singleton(implementation = Pg<Self>)]
        orders_db: Arc<Db>,
    }
})]
#[case::deprecated(parse_quote! {
    #[deprecated]
    #[static_dispatch_for(Database<Self> as Db)]
    struct Shop {
        #[singleton(implementation = Pg<Self>)]
        orders_db: Arc<Db>,
    }
})]
fn an_implementation_s_self_names_the_container(
    #[case] item: syn::ItemStruct,
    #[context] context: Context,
) {
    let plan = plan_for(item.clone());

    let checked = emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    );
    let fallbacks: Vec<_> = plan
        .dispatched_types
        .iter()
        .cloned()
        .map(DispatchedTypeFallback::Planned)
        .collect();
    let fallback = emit_fallback_aliases(&item, &fallbacks, &plan.syntax.runtime);

    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(quote::quote!(#checked #fallback)));
    });
}

/// The snapshots, laid out through syn, leave the empty generics out.
#[rstest]
#[case::plain(shop())]
#[case::allowed(allowed_shop())]
#[case::deprecated_and_allowed(deprecated_and_allowed_shop())]
fn the_alias_is_written_with_empty_generics_so_that_rustc_suggests_no_type_parameter(
    #[case] item: syn::ItemStruct,
) {
    let plan = plan_for(item);

    let tokens = emit_dispatched_types(
        plan.syntax,
        &plan.dispatched_types,
        &plan.syntax.vis,
        &plan.syntax.runtime,
    )
    .to_string();

    assert!(tokens.contains("type Db < > ="), "{tokens}");
    assert!(tokens.contains("type Orders < > ="), "{tokens}");
}

/// Where the container's allows are written on each item.
fn allowed_shop() -> syn::ItemStruct {
    let shop = shop();
    parse_quote!(#[allow(deprecated)] #shop)
}

fn deprecated_and_allowed_shop() -> syn::ItemStruct {
    let shop = allowed_shop();
    parse_quote!(#[deprecated] #shop)
}
