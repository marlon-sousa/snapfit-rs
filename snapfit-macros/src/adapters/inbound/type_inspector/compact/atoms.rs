//! Adapter: the tokens of one level of a group as words, lifetimes,
//! operators and groups, each to be spaced as written. Plays the role of
//! its parent.

use std::str::FromStr;

use proc_macro2::{Delimiter, Punct, Spacing, TokenStream, TokenTree};

use super::operator::Operator;

/// A token, or tokens written as one, such as `'a` or `::`.
pub(super) enum Atom {
    /// An identifier or a literal, as written.
    Word(String),
    Lifetime(String),
    /// An operator, and whether a punctuation mark follows it with no
    /// space.
    Op(Operator, Spacing),
    Group(Delimiter, TokenStream),
}

impl Atom {
    /// Whether the atom is the `=>` between a `match` arm's pattern and its
    /// value.
    pub(super) fn is_an_arrow_of_an_arm(&self) -> bool {
        matches!(self, Self::Op(Operator::FatArrow, _))
    }
}

/// The atoms of `tokens`, the contents of every invisible group a macro
/// left taken in place, so that they are spaced as if written by hand.
pub(super) fn atoms(tokens: TokenStream) -> Vec<Atom> {
    tokens
        .into_iter()
        .flat_map(without_invisible_group)
        .fold(Vec::new(), with_token)
}

fn without_invisible_group(token: TokenTree) -> Vec<TokenTree> {
    match token {
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => group
            .stream()
            .into_iter()
            .flat_map(without_invisible_group)
            .collect(),
        other => vec![other],
    }
}

/// `atoms` with `token` after them: joined to the operator before it when
/// they are written as one, or to the `'` before it as a lifetime.
fn with_token(mut atoms: Vec<Atom>, token: TokenTree) -> Vec<Atom> {
    match (atoms.pop(), token) {
        (Some(Atom::Op(Operator::Quote, Spacing::Joint)), TokenTree::Ident(ident)) => {
            atoms.push(Atom::Lifetime(format!("'{ident}")));
        }
        (Some(Atom::Op(first, Spacing::Joint)), TokenTree::Punct(punct)) => {
            match joined(first, &punct) {
                Some(operator) => atoms.push(Atom::Op(operator, punct.spacing())),
                None => atoms.extend([Atom::Op(first, Spacing::Joint), mark(&punct)]),
            }
        }
        (last, token) => atoms.extend(last.into_iter().chain([atom(token)])),
    }
    atoms
}

/// The operator `first` and `punct` written together make, if any.
fn joined(first: Operator, punct: &Punct) -> Option<Operator> {
    Operator::from_str(&format!("{}{}", first.as_ref(), punct.as_char())).ok()
}

fn atom(token: TokenTree) -> Atom {
    match token {
        TokenTree::Ident(ident) => Atom::Word(ident.to_string()),
        TokenTree::Literal(literal) => Atom::Word(literal.to_string()),
        TokenTree::Punct(punct) => mark(&punct),
        TokenTree::Group(group) => Atom::Group(group.delimiter(), group.stream()),
    }
}

/// A punctuation mark as an operator; every mark Rust has is one.
fn mark(punct: &Punct) -> Atom {
    match Operator::from_str(&punct.as_char().to_string()) {
        Ok(operator) => Atom::Op(operator, punct.spacing()),
        Err(_) => Atom::Word(punct.as_char().to_string()),
    }
}
