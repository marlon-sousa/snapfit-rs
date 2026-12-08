use quote::quote;
use syn::parse_quote;

use super::super::emit_factories;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::{compact, through_a_macro};

#[test]
fn a_borrowed_context_gives_the_inputs_struct_one_lifetime_and_a_documented_field() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[singleton]
            config: Arc<Config>,
            #[transient(deps = [config], context = &'_ Request, build = factory)]
            report: Report,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(
        code.contains(&compact(quote! {
            fn build_report(inputs: AppReportInputs<'_>) -> Report;
        })),
        "{code}"
    );
    assert!(
        code.contains(&compact(quote! {
            pub struct AppReportInputs<'a> {
                #[doc = "The container's `config`."]
                pub config: Arc<Config>,
                #[doc = "The context the caller passed to build `report` with."]
                pub context: &'a Request,
            }
        })),
        "{code}"
    );
}

#[test]
fn an_owned_or_static_context_gives_the_inputs_struct_no_lifetime() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = Query, build = factory)]
            matcher: Matcher,
            #[transient(context = &'static Region, build = factory)]
            tax: Tax,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(
        code.contains("fnbuild_matcher(inputs:AppMatcherInputs)->Matcher;"),
        "{code}"
    );
    assert!(
        code.contains("fnbuild_tax(inputs:AppTaxInputs)->Tax;"),
        "{code}"
    );
    assert!(code.contains("pubstructAppMatcherInputs{"), "{code}");
    assert!(code.contains("pubcontext:Query,"), "{code}");
    assert!(code.contains("pubstructAppTaxInputs{"), "{code}");
    assert!(code.contains("pubcontext:&'staticRegion,"), "{code}");
}

#[test]
fn a_borrowed_context_passed_through_a_macro_is_given_the_lifetime_inside_its_group() {
    let context = through_a_macro(quote!(&Request));
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = #context, build = factory)]
            report: Report,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(code.contains("pubstructAppReportInputs<'a>{"), "{code}");
    assert!(code.contains("pubcontext:&'aRequest,"), "{code}");
}

#[test]
fn a_context_that_binds_its_own_a_gives_the_inputs_struct_another_lifetime() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = &dyn for<'a> Fn(&'a str) -> String, build = factory)]
            greeting: Greeting,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(code.contains("pubstructAppGreetingInputs<'b>{"), "{code}");
    assert!(
        code.contains("pubcontext:&'bdynfor<'a>Fn(&'astr)->String,"),
        "{code}"
    );
}

#[test]
fn a_context_that_writes_every_letter_gives_the_inputs_struct_a_longer_lifetime() {
    let letters = ('a'..='z').map(lifetime);
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = &for<#(#letters),*> fn(), build = factory)]
            greeting: Greeting,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(code.contains("pubstructAppGreetingInputs<'zz>{"), "{code}");
    assert!(code.contains("pubcontext:&'zzfor<'a,"), "{code}");
}

#[test]
fn a_context_that_binds_a_raw_a_gives_the_inputs_struct_another_lifetime() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = &dyn for<'r#a> Fn(&'r#a str) -> String, build = factory)]
            greeting: Greeting,
        }
    });

    let code = compact(emit_factories(&plan));

    assert!(code.contains("pubstructAppGreetingInputs<'b>{"), "{code}");
}

fn lifetime(letter: char) -> syn::Lifetime {
    syn::Lifetime::new(&format!("'{letter}"), proc_macro2::Span::call_site())
}
