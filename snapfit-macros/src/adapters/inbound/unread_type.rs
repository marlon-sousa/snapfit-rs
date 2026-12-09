//! Adapter: the tokens of a value meant as a type that syn cannot read, cut
//! where the value ends, so that it is refused as no type beside the
//! problems after it.

use proc_macro2::TokenStream;
use syn::parse::ParseStream;
use syn::parse::discouraged::Speculative;

use crate::adapters::syntax::next_raw_token;

mod angle_depth;

pub(super) use angle_depth::AngleDepth;

/// The tokens up to the next comma outside a group, and outside angle
/// brackets when the last of them closes the value, so that
/// `HashMap<u8, Vec<(a b)>>` stays one value while `a < b, fallible = maybe`
/// and `a < b, deps = c > d` leave the settings after the first comma
/// readable. A `>` after a `-`, as in `fn() -> u8`, closes no bracket.
pub(super) fn to_next_comma(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    let angled = input.fork();
    let mut depth = AngleDepth::default();
    let written = std::iter::from_fn(|| depth.next_token(&angled)).collect();
    if depth.ends_the_value() {
        input.advance_to(&angled);
        return written;
    }
    std::iter::from_fn(|| next_raw_token(input)).collect()
}

#[cfg(test)]
mod tests;
