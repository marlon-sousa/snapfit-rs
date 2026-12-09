use quote::quote;
use syn::parse_quote;

use crate::adapters::outbound::dispatch_impls::emit_dispatch_impls;
use crate::adapters::read_dispatch_attribute;
use crate::test_support::pretty;
use crate::use_cases::plan_dispatch;

fn emitted(item: syn::Item) -> proc_macro2::TokenStream {
    let attribute = read_dispatch_attribute(&quote!(), &item).unwrap();
    let plan = plan_dispatch(&attribute).unwrap();
    emit_dispatch_impls(&plan)
}

#[test]
fn each_impl_assumes_every_supertrait_but_sized_relaxed_and_lifetimes() {
    let tokens = emitted(parse_quote!(
        trait Database<'a>: Named + ?Sized + Send + 'a {
            fn find(&self) -> u32;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

/// The check is for the last implementation, and leaves out the trait's
/// bounds on `Self`.
#[test]
fn each_supertrait_is_checked_with_the_trait_s_own_parameters() {
    let tokens = emitted(parse_quote!(
        trait Store<T>: Named<T>
        where
            T: Copy,
            Self: Clone,
        {
            fn find(&self) -> T;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}

/// The words name the supertrait and the trait.
#[test]
fn a_supertrait_that_cannot_be_dispatched_is_reported_in_words() {
    let tokens = emitted(parse_quote!(
        trait Shown: std::fmt::Display {
            fn shown(&self) -> String;
        }
    ));

    insta::assert_snapshot!(pretty(tokens));
}
