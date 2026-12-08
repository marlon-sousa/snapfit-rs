use quote::quote;
use syn::parse_quote;

use super::super::emit_getters_impl;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::compact;

#[test]
fn a_getter_with_a_borrowed_context_takes_it_and_passes_the_same_reference_on() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = &Request, build = factory)]
            filter: Filter,
            #[transient(context = &Request, build = factory)]
            page: Page,
            #[transient(deps = [filter, page], context = &Request)]
            report: Report,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(
        code.contains(&compact(quote! {
            #[doc = "Builds a new `report` for this call, with the context it is given."]
            pub fn get_report(&self, context: &Request) -> Report {
                <Report>::new(
                    <App as AppFactories>::build_filter(AppFilterInputs { context }),
                    <App as AppFactories>::build_page(AppPageInputs { context })
                )
            }
        })),
        "{code}"
    );
    assert!(
        code.contains(&compact(quote! {
            pub fn get_filter(&self, context: &Request) -> Filter {
                <App as AppFactories>::build_filter(AppFilterInputs { context })
            }
        })),
        "{code}"
    );
}

#[test]
fn an_owned_context_is_cloned_for_each_dependency_but_the_last_which_takes_it() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = Query, build = factory)]
            first: Matcher,
            #[transient(context = Query, build = factory)]
            second: Matcher,
            #[transient(deps = [first, second], context = Query)]
            search: Search,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(
        code.contains(&compact(quote! {
            pub fn get_search(&self, context: Query) -> Search {
                <Search>::new(
                    {
                        let context = <Query as ::std::clone::Clone>::clone(&context);
                        <App as AppFactories>::build_first(AppFirstInputs { context })
                    },
                    <App as AppFactories>::build_second(AppSecondInputs { context })
                )
            }
        })),
        "{code}"
    );
}

#[test]
fn a_getter_whose_value_takes_no_context_drops_it_once_the_value_is_built() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[singleton]
            config: Arc<Config>,
            #[transient(deps = [config], context = &Request)]
            stamp: Stamp,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(
        code.contains(&compact(quote! {
            pub fn get_stamp(&self, context: &Request) -> Stamp {
                let _ = context;
                <Stamp>::new(<Arc<Config> as ::std::clone::Clone>::clone(&self.config))
            }
        })),
        "{code}"
    );
}

#[test]
fn a_transient_without_a_context_passes_none_to_one_without() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient]
            cart: Cart,
            #[transient(deps = [cart])]
            order: Order,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    assert!(
        code.contains(&compact(quote! {
            pub fn get_order(&self) -> Order { <Order>::new(<Cart>::new()) }
        })),
        "{code}"
    );
}

#[test]
fn a_fallible_getter_with_a_context_tries_it_with_the_context_it_is_given() {
    let plan = plan_for(parse_quote! {
        struct App {
            #[transient(context = &Request, build = factory, fallible = true)]
            filter: Filter,
            #[transient(deps = [filter], context = &Request)]
            report: Report,
        }
    });

    let code = compact(emit_getters_impl(&plan));

    let doc = compact(quote! {
        #[doc = "Builds a new `report` for this call, with the context it is given, or returns the error of the first field that fails to build."]
    });
    let signature = compact(quote! {
        pub fn try_get_report(&self, context: &Request) -> ::std::result::Result<Report, ::snapfit::BuildError>
    });
    assert!(code.contains(&format!("{doc}{signature}{{")), "{code}");
}

#[test]
fn a_transient_with_no_context_or_another_receives_the_provider() {
    let code = compact(emit_getters_impl(&plan_for(parse_quote! {
        struct Desk {
            #[transient(context = &Guest, build = factory)]
            greeting: Greeting,
            #[transient(deps = [greeting])]
            bellhop: Bellhop,
            #[transient(deps = [greeting], context = &Visitor)]
            usher: Usher,
        }
    })));

    assert!(
        code.contains(&compact(quote! {
            pub fn get_bellhop(&self) -> Bellhop {
                <Bellhop>::new(DeskGreetingProvider {})
            }
        })),
        "{code}"
    );
    assert!(
        code.contains(&compact(quote! {
            pub fn get_usher(&self, context: &Visitor) -> Usher {
                let _ = context;
                <Usher>::new(DeskGreetingProvider {})
            }
        })),
        "{code}"
    );
}
