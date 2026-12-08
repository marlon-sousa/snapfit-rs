//! Adapter: the tokens of a dispatch attribute, cut into the parts the
//! reader checks one by one. Plays the role of its parent.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::parse::{Parse, ParseStream};

use super::super::unread_type::{AngleDepth, to_next_comma};
use crate::adapters::syntax::{reads_to_its_end, type_value};

use derive_new::new;

/// `<Trait>`, then `as <Name>` when it is written, then whatever follows
/// before the first comma, which should be nothing.
pub(super) struct Head {
    pub(super) trait_path: syn::Path,
    pub(super) name: Option<syn::Path>,
    pub(super) rest: TokenStream,
}

impl Parse for Head {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let trait_path = input.parse()?;
        let name = match input.parse::<Option<syn::Token![as]>>()? {
            Some(_) => Some(input.parse()?),
            None => None,
        };
        let rest = input.parse()?;
        Ok(Self {
            trait_path,
            name,
            rest,
        })
    }
}

/// The parts between the attribute's commas, leaving out empty ones, such
/// as the one a trailing comma leaves. A comma between angle brackets, as in
/// `Store<A, B>`, is part of its type.
pub(super) fn chunks(tokens: TokenStream) -> Vec<TokenStream> {
    let mut chunks = tokens.into_iter().fold(Cut::new(), Cut::with).chunks;
    chunks.retain(|chunk| !chunk.is_empty());
    chunks
}

/// The chunks cut so far, and the angle brackets open before the next token.
#[derive(new)]
struct Cut {
    #[new(value = "vec![TokenStream::new()]")]
    chunks: Vec<TokenStream>,
    #[new(default)]
    depth: AngleDepth,
}

impl Cut {
    fn with(mut self, tree: TokenTree) -> Self {
        let cuts = matches!(&tree, TokenTree::Punct(punct) if punct.as_char() == ',')
            && self.depth.is_closed();
        self.depth.pass(&tree);
        match (cuts, self.chunks.last_mut()) {
            (true, _) => self.chunks.push(TokenStream::new()),
            (false, Some(chunk)) => chunk.extend([tree]),
            (false, None) => {}
        }
        self
    }
}

/// `<name> = <value>`, as the setting's word and the tokens after `=`.
pub(super) fn setting_name(setting: &TokenStream) -> Option<(syn::Ident, TokenStream)> {
    let mut trees = setting.clone().into_iter();
    let (Some(TokenTree::Ident(name)), Some(TokenTree::Punct(equals))) =
        (trees.next(), trees.next())
    else {
        return None;
    };
    (equals.as_char() == '=').then(|| (name, trees.collect()))
}

/// What square brackets hold, also when a macro passes the list as one
/// value; `None` when the value is anything else.
pub(super) fn bracketed(value: TokenStream) -> Option<TokenStream> {
    let mut trees = value.into_iter();
    let (Some(TokenTree::Group(group)), None) = (trees.next(), trees.next()) else {
        return None;
    };
    match group.delimiter() {
        Delimiter::Bracket => Some(group.stream()),
        Delimiter::None => bracketed(group.stream()),
        Delimiter::Parenthesis | Delimiter::Brace => None,
    }
}

/// One entry of a list: a type up to the next comma, so that a comma among
/// its generic arguments stays inside it, or else the tokens of a value that
/// is no type, read as `to_next_comma` says, which are none for an empty
/// entry.
pub(super) fn entry(input: ParseStream<'_>) -> syn::Result<TokenStream> {
    if reads_to_its_end(input, type_value) {
        return type_value(input);
    }
    to_next_comma(input)
}
