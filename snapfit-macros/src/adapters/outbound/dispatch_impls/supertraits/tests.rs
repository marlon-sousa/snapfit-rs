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
    insta::assert_snapshot!(pretty(emitted(parse_quote!(
        trait Database<'a>: Named + ?Sized + Send + 'a {
            fn find(&self) -> u32;
        }
    ))));
}

#[test]
fn each_supertrait_is_checked_for_the_last_implementation_with_the_trait_s_own_parameters_but_its_bounds_on_self()
 {
    insta::assert_snapshot!(pretty(emitted(parse_quote!(
        trait Store<T>: Named<T>
        where
            T: Copy,
            Self: Clone,
        {
            fn find(&self) -> T;
        }
    ))));
}

#[test]
fn a_supertrait_that_cannot_be_dispatched_is_reported_in_words_naming_it_and_the_trait() {
    insta::assert_snapshot!(pretty(emitted(parse_quote!(
        trait Shown: std::fmt::Display {
            fn shown(&self) -> String;
        }
    ))));
}
