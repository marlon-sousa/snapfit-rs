//! Tests: the getters of transients whose async fresh values are joined
//! under `concurrent_build = true`.

use quote::quote;
use rstest::{Context, rstest};
use syn::parse_quote;

use super::super::emit_getters_impl;
use crate::adapters::outbound::test_support::plan_with_settings;
use crate::test_support::pretty;

/// Also shows that a singleton and a sync fresh value the offer receives
/// are bound beside the futures, in the order `deps` lists them, and that
/// the provider's getter is unchanged.
#[test]
fn a_getter_joins_the_async_fresh_values_it_receives() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Market {
                #[singleton]
                desk: Arc<Desk>,
                #[transient(async = true)]
                quote: Quote,
                #[transient]
                note: Note,
                #[transient(async = true)]
                stock: Stock,
                #[transient(deps = [desk, quote, note, stock])]
                offer: Offer,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

/// Without the setting, the same offer awaits each fresh value before the
/// next one starts, joining none.
#[test]
fn a_getter_awaits_each_async_fresh_value_in_turn_without_concurrent_build() {
    let plan = plan_with_settings(
        quote!(concurrent_build = false),
        parse_quote! {
            struct Market {
                #[transient(async = true)]
                quote: Quote,
                #[transient(async = true)]
                stock: Stock,
                #[transient(deps = [quote, stock])]
                offer: Offer,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

/// Also shows that each value checks that no build has failed before it is
/// built, at every depth, and that a fresh value's failure is kept as the
/// getter's error.
#[rstest]
#[case::boxed(quote!())]
#[case::typed(quote!(, error = RateDown))]
fn a_getter_that_can_fail_drains_its_fresh_values_after_the_first_failure(
    #[case] error: proc_macro2::TokenStream,
    #[context] context: Context,
) {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Agency {
                #[transient(async = true)]
                ledger: Ledger,
                #[transient(deps = [ledger])]
                summary: Summary,
                #[transient(async = true, fallible = true #error)]
                rate: Rate,
                #[transient(deps = [summary, rate])]
                booking: Booking,
            }
        },
    );

    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
    });
}

#[test]
fn a_getter_awaits_its_only_async_fresh_value_without_joining_it() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Market {
                #[transient(async = true)]
                quote: Quote,
                #[transient(deps = [quote])]
                offer: Offer,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

/// Each depth joins its own async fresh values: the offer joins its quote
/// and its stock, and the booking joins its offer with its rate.
#[test]
fn a_getter_joins_the_fresh_values_of_each_depth_on_their_own() {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Market {
                #[transient(async = true)]
                quote: Quote,
                #[transient(async = true)]
                stock: Stock,
                #[transient(deps = [quote, stock])]
                offer: Offer,
                #[transient(async = true)]
                rate: Rate,
                #[transient(deps = [offer, rate])]
                booking: Booking,
            }
        },
    );

    insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
}

/// An owned context is cloned for each future but the last, before any
/// future is made, and the last future moves it in; a borrowed one is
/// copied into each future.
#[rstest]
#[case::owned(quote!(Choice))]
#[case::borrowed(quote!(&Choice))]
fn a_getter_hands_its_context_to_each_future_that_needs_it(
    #[case] choice: proc_macro2::TokenStream,
    #[context] context: Context,
) {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Market {
                #[transient(async = true, build = factory, context = #choice)]
                quote: Quote,
                #[transient(async = true, build = factory, context = #choice)]
                stock: Stock,
                #[transient(deps = [quote, stock], context = #choice)]
                offer: Offer,
            }
        },
    );

    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
    });
}

/// One field passed to two setters is received twice, each under a local
/// of its own.
#[rstest]
#[case::joined(quote!())]
#[case::drained(quote!(, fallible = true))]
fn a_getter_receives_one_field_passed_to_two_setters_twice(
    #[case] fallible: proc_macro2::TokenStream,
    #[context] context: Context,
) {
    let plan = plan_with_settings(
        quote!(concurrent_build = true),
        parse_quote! {
            struct Market {
                #[transient(async = true #fallible)]
                quote: Quote,
                #[transient(deps = [first = quote, second = quote], build = builder)]
                pair: Pair,
            }
        },
    );

    insta::with_settings!({ snapshot_suffix => context.description.unwrap() }, {
        insta::assert_snapshot!(pretty(emit_getters_impl(&plan)));
    });
}
