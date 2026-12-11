use quote::quote;
use syn::parse_quote;

use super::*;
use crate::adapters::read_dispatch_attribute;
use crate::test_support::pretty;
use crate::use_cases::plan_dispatch;

fn emitted(item: syn::Item) -> proc_macro2::TokenStream {
    let attribute = read_dispatch_attribute(&quote!(), &item).unwrap();
    let plan = plan_dispatch(&attribute).unwrap();
    emit_dispatch_impls(&plan)
}

#[test]
fn either_forwards_each_method_to_the_variant_it_holds_and_only_to_the_last_implementation() {
    let tokens = emitted(parse_quote!(
        trait Database {
            fn find(&self, id: u32) -> Option<Order>;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn associated_types_come_from_the_first_implementation_and_the_rest_must_agree() {
    let tokens = emitted(parse_quote!(
        trait Database {
            type Row;
            fn rows(&self) -> Vec<Self::Row>;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn the_trait_s_parameters_and_where_clause_are_carried_without_their_defaults() {
    let tokens = emitted(parse_quote!(
        trait Store<'a, T: Clone = u32, const N: usize = 3>
        where
            T: 'a,
        {
            fn put(&self, item: &'a T);
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_method_returning_self_is_rebuilt_into_the_variant_it_came_from() {
    let tokens = emitted(parse_quote!(
        trait Database {
            fn renamed(self) -> Self;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn an_async_method_is_awaited_and_an_unsafe_one_called_in_an_unsafe_block() {
    let tokens = emitted(parse_quote!(
        trait Database {
            async fn ping(&self) -> bool;
            unsafe fn raw(&self) -> u8;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_generic_method_passes_its_type_parameters_and_not_its_lifetimes() {
    let tokens = emitted(parse_quote!(
        trait Database {
            fn made<'a, T: Default, const N: usize>(&'a self) -> T;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn an_argument_written_as_a_pattern_or_mut_is_passed_on_by_a_plain_name() {
    let tokens = emitted(parse_quote!(
        trait Database {
            fn shown(mut self, (a, b): (u32, u32), mut count: u8) -> String {
                String::new()
            }
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_mut_reference_receiver_keeps_its_mut() {
    let tokens = emitted(parse_quote!(
        trait Database {
            fn store(&mut self, id: u32);
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_cfg_on_an_item_is_kept_on_its_forwarding_item() {
    let tokens = emitted(parse_quote!(
        trait Database {
            #[cfg(test)]
            fn reset(&self);
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

/// The impls and the supertrait check keep the trait's lint levels, the
/// impls those of each associated type too, which their bounds name, and
/// each forwarding item its item's, a deprecation as `allow(deprecated)`
/// under its `cfg_attr`'s condition; a method that sets none allows nothing.
#[test]
fn the_impls_keep_the_lint_levels_of_the_trait_and_of_each_item() {
    let tokens = emitted(parse_quote!(
        #[deprecated = "use Light"]
        #[allow(deprecated)]
        trait Lamp: Bulb {
            #[cfg_attr(test, deprecated = "use Shade")]
            type Glass;
            #[deprecated = "shine instead"]
            fn glow(&self) -> u32;
            #[cfg_attr(all(), deprecated = "shine instead")]
            fn flicker(&self) -> u32;
            fn shine(&self) -> u32;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}
