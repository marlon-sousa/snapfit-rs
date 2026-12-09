use quote::quote;
use syn::parse_quote;

use super::super::emit_factories;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::{pretty, through_a_macro};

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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[test]
fn a_context_that_binds_its_own_a_gives_the_inputs_struct_another_lifetime() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = &dyn for<'a> Fn(&'a str) -> String, build = factory)]
            greeting: Greeting,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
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

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

#[test]
fn a_context_that_binds_a_raw_a_gives_the_inputs_struct_another_lifetime() {
    let plan = plan_for(parse_quote! {
        pub struct App {
            #[transient(context = &dyn for<'r#a> Fn(&'r#a str) -> String, build = factory)]
            greeting: Greeting,
        }
    });

    insta::assert_snapshot!(pretty(emit_factories(&plan)));
}

fn lifetime(letter: char) -> syn::Lifetime {
    syn::Lifetime::new(&format!("'{letter}"), proc_macro2::Span::call_site())
}
