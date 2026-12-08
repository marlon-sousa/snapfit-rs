//! Unit tests: a reference context's plain spelling, and when it leaves a
//! lifetime undeclared.

use quote::quote;

use super::read;

#[test]
fn a_references_plain_spelling_is_free_only_when_it_leaves_no_lifetime_undeclared() {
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
        (
            quote!(&'static mut fn(&'static str)),
            "&'static fn(&'static str)",
        ),
        (quote!(&'_ mut dyn Fn(&'_ str)), "&dyn Fn(&'_ str)"),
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
        quote!(&'a mut fn(&'r#a str)),
    ] {
        assert_eq!(plain(written.clone()), None, "{written}");
    }
}
