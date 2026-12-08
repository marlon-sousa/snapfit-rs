use proc_macro2::TokenStream;
use quote::quote;

use super::context_of;
use crate::domain::{Borrowing, SelfMention, StrayLifetime};
use crate::test_support::through_a_macro;

fn read(tokens: TokenStream) -> crate::domain::Context<syn::Type> {
    context_of(&syn::parse2(tokens).unwrap()).unwrap()
}

#[test]
fn the_outer_reference_says_how_the_getter_takes_the_context() {
    let cases = [
        (quote!(ReportRequest), Borrowing::Owned),
        (quote!(&ReportRequest), Borrowing::Shared),
        (quote!(&'_ ReportRequest), Borrowing::Shared),
        (quote!(&'a ReportRequest), Borrowing::Shared),
        (quote!(&'static ReportRequest), Borrowing::SharedStatic),
        (quote!(&mut ReportRequest), Borrowing::Exclusive),
        (through_a_macro(quote!(&ReportRequest)), Borrowing::Shared),
    ];
    for (written, borrowing) in cases {
        assert_eq!(read(written.clone()).borrowing, borrowing, "{written}");
    }
}

#[test]
fn every_lifetime_but_static_and_the_outer_references_own_is_stray() {
    let named = || StrayLifetime::Named("'a".to_string());
    let cases = [
        (quote!(&ReportRequest), vec![]),
        (quote!(&'_ ReportRequest), vec![]),
        (quote!(&'static Request<'static>), vec![]),
        (quote!(&'a ReportRequest), vec![named()]),
        (quote!(Request<'a>), vec![named()]),
        (quote!(Request<'_>), vec![StrayLifetime::Placeholder]),
        (quote!(&Request<'_>), vec![StrayLifetime::Placeholder]),
        (quote!(&&ReportRequest), vec![StrayLifetime::LeftOut]),
        (quote!(Box<dyn Report + 'a>), vec![named()]),
    ];
    for (written, strays) in cases {
        assert_eq!(read(written.clone()).stray_lifetimes, strays, "{written}");
    }
}

#[test]
fn each_stray_lifetime_is_kept_once_in_the_order_first_met() {
    let named = |name: &str| StrayLifetime::Named(name.to_string());
    let cases = [
        (quote!((&A, &B)), vec![StrayLifetime::LeftOut]),
        (
            quote!((&'a R, &'b R, &'a R)),
            vec![named("'a"), named("'b")],
        ),
        (
            quote!((&'_ R, &R, &'_ R)),
            vec![StrayLifetime::Placeholder, StrayLifetime::LeftOut],
        ),
    ];
    for (written, strays) in cases {
        assert_eq!(read(written.clone()).stray_lifetimes, strays, "{written}");
    }
}

#[test]
fn the_lifetimes_of_fn_types_and_the_fn_traits_are_their_own() {
    let cases = [
        quote!(Box<dyn Fn(&str) -> String>),
        quote!(&dyn FnMut(&'a str)),
        quote!(Box<dyn FnOnce(&str, &str)>),
        quote!(fn(&str) -> &str),
        quote!(&for<'a> fn(&'a str)),
        quote!(Box<dyn for<'a> Fn(&'a str) -> &'a str>),
        quote!(&dyn for<'a> FnMut(&'a str)),
    ];
    for written in cases {
        assert_eq!(read(written.clone()).stray_lifetimes, vec![], "{written}");
    }
}

#[test]
fn self_anywhere_in_the_context_is_seen() {
    let cases = [
        (quote!(ReportRequest), SelfMention::Absent),
        (quote!(&Self), SelfMention::Present),
        (quote!(Vec<Self>), SelfMention::Present),
        (quote!(Box<dyn Fn(Self)>), SelfMention::Present),
    ];
    for (written, mention) in cases {
        assert_eq!(read(written.clone()).self_mention, mention, "{written}");
    }
}

#[test]
fn two_spellings_read_the_same_way_compare_equal() {
    let by_hand = read(quote!(&ReportRequest)).compared;
    let grouped_name = through_a_macro(quote!(ReportRequest));
    let same = [
        quote!(&'_ ReportRequest),
        through_a_macro(quote!(&ReportRequest)),
        quote!(&#grouped_name),
    ];
    for written in same {
        assert_eq!(read(written.clone()).compared, by_hand, "{written}");
    }
}

#[test]
fn a_type_a_macro_passes_is_compared_as_typed_by_hand_wherever_it_is() {
    let request = through_a_macro(quote!(Request));
    let cases = [
        (quote!(Option<#request>), quote!(Option<Request>)),
        (quote!(&dyn Lookup<#request>), quote!(&dyn Lookup<Request>)),
        (quote!(Box<dyn Fn(#request)>), quote!(Box<dyn Fn(Request)>)),
        (
            quote!(Box<dyn Iterator<Item = #request>>),
            quote!(Box<dyn Iterator<Item = Request>>),
        ),
        (quote!(fn(#request)), quote!(fn(Request))),
        (quote!(<#request as Tr>::X), quote!(<Request as Tr>::X)),
        (quote!(&'_ #request), quote!(&Request)),
    ];
    for (by_macro, by_hand) in cases {
        assert_eq!(
            read(by_macro.clone()).compared,
            read(by_hand).compared,
            "{by_macro}"
        );
    }
}

#[test]
fn a_type_that_does_not_read_once_ungrouped_drops_its_outer_placeholder() {
    let object = through_a_macro(quote!(dyn Lookup + Send));
    assert_eq!(
        read(quote!(&'_ #object)).compared,
        read(quote!(&#object)).compared
    );
}

#[test]
fn other_spellings_of_one_type_compare_different() {
    let by_hand = read(quote!(&ReportRequest)).compared;
    let different = [
        quote!(&self::ReportRequest),
        quote!(&'static ReportRequest),
        quote!(ReportRequest),
    ];
    for written in different {
        assert_ne!(read(written.clone()).compared, by_hand, "{written}");
    }
}

#[test]
fn the_context_is_shown_as_written() {
    assert_eq!(
        read(quote!(&'a Request<'_>)).shown.as_str(),
        "&'a Request<'_>"
    );
}

#[test]
fn a_reference_whose_borrowed_type_holds_nothing_to_refuse_is_given_plainly() {
    let plain = |tokens| {
        read(tokens)
            .plain_reference
            .filter(|plain| plain.borrowed_lifetimes.is_none())
            .map(|plain| plain.spelling.as_str().to_string())
    };
    let given = [
        (quote!(&mut Address), "&Address"),
        (quote!(&'a Address), "&Address"),
        (quote!(&'a mut Vec<Address>), "&Vec<Address>"),
        (quote!(&'static mut Address), "&'static Address"),
        (
            quote!(&'_ dyn Fn(&str) -> String),
            "&dyn Fn(&str) -> String",
        ),
    ];
    for (written, expected) in given {
        assert_eq!(
            plain(written.clone()).as_deref(),
            Some(expected),
            "{written}"
        );
    }
    for written in [
        quote!(Address),
        quote!(&mut &Address),
        quote!(&'a Request<'a>),
        quote!(&'a mut dyn Fn(&'a str)),
        quote!(&'a mut fn(&'a str)),
        quote!(&'r#a mut fn(&'a str)),
    ] {
        assert_eq!(plain(written.clone()), None, "{written}");
    }
}
