use quote::quote;
use rstest::rstest;

use super::*;
use crate::adapters::outbound::emit_container;
use crate::adapters::outbound::test_support::{plan_for, plan_with_settings};
use crate::test_support::{compact, pretty};

/// Each item is written under the container's allows, in the order written,
/// before its own; an item with none is left as it is, and so are tokens
/// that are no items.
#[rstest]
#[case::allows(quote!(#[allow(deprecated)] #[deny(unused)] #[expect(dead_code)] #[derive(Clone)]), quote!(#[doc = "x"] impl Shop {} const _: () = {};), quote!(#[allow(deprecated)] #[allow(dead_code)] #[doc = "x"] impl Shop {} #[allow(deprecated)] #[allow(dead_code)] const _: () = {};))]
#[case::no_allows(quote!(#[derive(Clone)]), quote!(impl Shop {}), quote!(impl Shop {}))]
#[case::no_items(quote!(#[allow(deprecated)]), quote!(let shop), quote!(let shop))]
fn each_item_is_written_under_the_allows_of_the_container(
    #[case] attributes: TokenStream,
    #[case] items: TokenStream,
    #[case] expected: TokenStream,
) {
    let container: syn::ItemStruct = parse_quote!(#attributes struct Shop;);
    let written = under_container_allows(&container.attrs, items);
    assert_eq!(compact(written), compact(expected));
}

/// Everywhere a type `old` or `till` names is written, it is under the
/// field's own allow, and nothing `new`, `cart` or `basket` names is.
#[test]
fn what_a_field_names_is_written_under_its_own_allows_alone() {
    let plan = plan_for(parse_quote! {
        #[static_dispatch_for(Database as Db)]
        #[extend_static_dispatch(Db, [self::OldDb])]
        struct Shop {
            #[singleton]
            #[allow(deprecated)]
            old: Arc<Old>,
            #[singleton]
            new: Arc<New>,
            #[singleton(implementation = OldDb)]
            #[expect(deprecated)]
            db: Arc<Db>,
            #[transient(deps = [old], build = constructor(open), fallible = true, error = Jammed)]
            #[allow(deprecated)]
            till: Till,
            #[transient(deps = [old, new, till], fallible = true, error = Torn)]
            cart: Cart,
            #[transient(deps = [old, new], build = factory, context = u8)]
            basket: Basket,
        }
    });

    insta::assert_snapshot!(pretty(emit_container(&plan)));
}

/// So it is in a concurrent build, whose shared singletons are cloned at the
/// end, and in a getter that joins its fresh values.
#[test]
fn what_a_field_names_is_written_under_its_own_allows_when_concurrent() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Shop {
                #[singleton(async = true)]
                #[allow(deprecated)]
                old: Arc<Old>,
                #[singleton(deps = [old])]
                new: Arc<New>,
                #[transient(async = true)]
                #[allow(deprecated)]
                left: Old,
                #[transient(async = true)]
                right: New,
                #[transient(deps = [left, right])]
                pair: Pair,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_container(&plan)));
}
