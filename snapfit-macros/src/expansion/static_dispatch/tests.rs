use quote::quote;

use super::*;
use crate::test_support::{compact, pretty};

/// The messages of the `compile_error!` calls in `tokens`, in order.
fn compile_errors(tokens: &TokenStream) -> Vec<String> {
    let file: syn::File = syn::parse2(tokens.clone()).unwrap();
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Macro(item) => Some(
                syn::parse2::<syn::LitStr>(item.mac.tokens.clone())
                    .unwrap()
                    .value(),
            ),
            _ => None,
        })
        .collect()
}

#[test]
fn the_trait_is_kept_as_written_and_followed_by_its_two_impls() {
    let tokens = static_dispatch_attribute(
        quote!(),
        quote!(
            pub trait Database {
                fn find(&self, id: u32) -> Option<Order>;
            }
        ),
    );

    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_trait_marked_again_is_kept_as_written_with_one_error_at_the_next_mark_and_no_impl() {
    let tokens = static_dispatch_attribute(
        quote!(),
        quote!(
            #[doc = "Where the orders are kept."]
            #[static_dispatch]
            pub trait Database {
                fn create() -> Self;
            }
        ),
    );

    let errors = compile_errors(&tokens);
    assert_eq!(
        errors,
        [
            "trait 'Database' carries #[snapfit::static_dispatch] more than once, and each one would write the impls that dispatch it again; keep only one"
        ]
    );
    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn a_refused_trait_is_kept_as_written_beside_every_error_and_gets_no_impl() {
    let tokens = static_dispatch_attribute(
        quote!(remote = other::Database),
        quote!(
            pub trait Database {
                const LIMIT: usize;
                fn create() -> Self;
            }
        ),
    );

    assert_eq!(
        compile_errors(&tokens),
        [
            "#[snapfit::static_dispatch(remote = ...)] is planned for a future version of snapfit and is not implemented yet",
            "associated const 'LIMIT' in trait 'Database' could have a different value in each implementation, so static dispatch cannot forward it; make it a method instead, such as fn limit(&self) -> usize",
            "method 'create' in trait 'Database' has no receiver, so a dispatched value has no implementation to call it on; take self, &self or &mut self, or move the function out of the trait",
        ]
    );
    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn the_attribute_on_a_struct_keeps_the_struct_beside_its_error() {
    let tokens = static_dispatch_attribute(
        quote!(),
        quote!(
            pub struct Database;
        ),
    );

    assert_eq!(
        compile_errors(&tokens),
        [
            "#[snapfit::static_dispatch] goes on a trait, and this item is not one; put it on the trait the container dispatches"
        ]
    );
    insta::assert_snapshot!(pretty(tokens));
}

#[test]
fn tokens_that_are_no_item_are_syn_s_own_error() {
    let tokens = static_dispatch_attribute(quote!(), quote!(not an item));

    assert!(compact(&tokens).contains("compile_error"));
}
