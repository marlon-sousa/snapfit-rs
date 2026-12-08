use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{ParseStream, Parser};

use super::*;

#[test]
fn a_value_meant_as_a_type_reads_to_the_comma_outside_angle_brackets_that_close() {
    let cases = [
        (
            quote!(HashMap<u8, Vec<(a b)>>, fallible = maybe),
            quote!(HashMap<u8, Vec<(a b)>>),
        ),
        (quote!(fn(u8) -> (a b), deps = [a]), quote!(fn(u8) -> (a b))),
        (
            quote!(Box<dyn Fn() -> Vec<(a b), A>>, x),
            quote!(Box<dyn Fn() -> Vec<(a b), A>>),
        ),
        (quote!(a < b, fallible = maybe), quote!(a < b)),
        (quote!(a < b, deps = c > d, x), quote!(a < b)),
        (quote!(Vec<(a b)>), quote!(Vec<(a b)>)),
        (quote!((a b)), quote!((a b))),
        (quote!(, deps = [a]), quote!()),
    ];
    let read = |input: ParseStream<'_>| {
        let written = to_next_comma(input)?;
        input.parse::<TokenStream>()?;
        Ok(written)
    };
    for (args, written) in cases {
        let given = args.to_string();
        let read = read.parse2(args).map(|read| read.to_string());
        assert_eq!(read.ok(), Some(written.to_string()), "{given}");
    }
}
