use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;
use syn::parse::{ParseStream, Parser};

use super::*;

/// What `to_next_comma` reads from `args`, once the rest is read too.
fn read(args: TokenStream) -> Option<String> {
    let to_comma_then_rest = |input: ParseStream<'_>| {
        let written = to_next_comma(input)?;
        input.parse::<TokenStream>()?;
        Ok(written)
    };
    to_comma_then_rest
        .parse2(args)
        .map(|written| written.to_string())
        .ok()
}

#[rstest]
#[case::comma_inside_closed_brackets(
    quote!(HashMap<u8, Vec<(a b)>>, fallible = maybe),
    quote!(HashMap<u8, Vec<(a b)>>)
)]
#[case::fn_type(quote!(fn(u8) -> (a b), deps = [a]), quote!(fn(u8) -> (a b)))]
#[case::arrow_inside_brackets(
    quote!(Box<dyn Fn() -> Vec<(a b), A>>, x),
    quote!(Box<dyn Fn() -> Vec<(a b), A>>)
)]
#[case::less_than(quote!(a < b, fallible = maybe), quote!(a < b))]
#[case::comparisons_across_a_setting(quote!(a < b, deps = c > d, x), quote!(a < b))]
#[case::no_comma(quote!(Vec<(a b)>), quote!(Vec<(a b)>))]
#[case::group(quote!((a b)), quote!((a b)))]
#[case::nothing_before_the_comma(quote!(, deps = [a]), quote!())]
fn a_value_meant_as_a_type_reads_to_the_comma_outside_angle_brackets_that_close(
    #[case] args: TokenStream,
    #[case] written: TokenStream,
) {
    assert_eq!(read(args), Some(written.to_string()));
}
