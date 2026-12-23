//! Adapter: the atoms of a group written out with the spaces a person
//! writes between them. Plays the role of its parent.

use itertools::Itertools;
use proc_macro2::TokenStream;
use syn::Token;
use syn::punctuated::Punctuated;

use super::atoms::{Atom, atoms};
use crate::adapters::syntax::values_listed;

mod angles;
mod context;
mod groups;
mod keyword;
mod operators;
mod written_last;

use std::str::FromStr;

use context::Context;
use keyword::Keyword;
use written_last::{Frame, Last, Reads};

/// The text written so far at one level of a group.
struct Printer {
    text: String,
    last: Last,
    context: Context,
    frames: Vec<Frame>,
    reads: Reads,
    /// The place of the atom being written among the atoms of its level.
    position: usize,
    /// The places of the atoms that compare, such as a `<` that never
    /// closes, which are written as operators.
    comparisons: Vec<usize>,
}

/// `tokens` written out as a type, with a person's spaces.
pub(super) fn written_type(tokens: TokenStream) -> String {
    written(tokens, Context::Type)
}

/// `tokens` written out as a value, with a person's spaces.
pub(super) fn written_expression(tokens: TokenStream) -> String {
    written(tokens, Context::Expression)
}

/// `tokens` written in `context`. A list of values that is no list of
/// types, such as `Foo<u8>, |x| x` in parentheses or square brackets
/// refused as a type, is written entry by entry. A `<` that never closes compares, as in
/// `context = 1 < 2`, and the tokens are written again with that `<` as a
/// comparison, so that a type beside it, as in `(Foo<u8>, a < b)`, keeps
/// its generic arguments; a type that holds an operator only a value has,
/// as in `context = a < b && c > d`, is written again as a value.
fn written(tokens: TokenStream, context: Context) -> String {
    let values = if matches!(context, Context::Type | Context::ArrayElement) {
        values_listed(&tokens)
    } else {
        None
    };
    match values {
        Some(values) => written_each(values),
        None => written_comparing(tokens, context, Vec::new()),
    }
}

/// `values` written one by one, with their commas.
fn written_each(values: Punctuated<TokenStream, Token![,]>) -> String {
    let trailing = if values.trailing_punct() { "," } else { "" };
    written_one_by_one(values.into_iter().collect()) + trailing
}

/// `pieces` written one by one as types, with a comma after each but the
/// last and a space before each but an empty one, as in `a = 1,, b = 2`.
pub(super) fn written_one_by_one(pieces: Vec<TokenStream>) -> String {
    let mut written = pieces
        .into_iter()
        .map(written_type)
        .map(spaced_unless_empty);
    written.join(",").trim_start().to_owned()
}

fn spaced_unless_empty(piece: String) -> String {
    if piece.is_empty() {
        piece
    } else {
        format!(" {piece}")
    }
}

/// `tokens` written in `context`, with the atoms at `comparisons` written
/// as comparisons.
fn written_comparing(tokens: TokenStream, context: Context, comparisons: Vec<usize>) -> String {
    let printer = Printer {
        text: String::new(),
        last: Last::Start,
        context,
        frames: Vec::new(),
        reads: Reads::AsATypeCould,
        position: 0,
        comparisons,
    };
    let printed = atoms(tokens.clone())
        .into_iter()
        .enumerate()
        .fold(printer, Printer::with);
    let open = printed.open_angles();
    if !open.is_empty() {
        let comparisons = printed.comparisons.into_iter().chain(open).collect();
        written_comparing(tokens, context, comparisons)
    } else if context.is_type() && printed.reads.is_as_only_a_value_could() {
        written(tokens, Context::Expression)
    } else {
        printed.text
    }
}

impl Printer {
    fn with(mut self, (position, atom): (usize, Atom)) -> Self {
        self.position = position;
        match atom {
            Atom::Word(word) => self.word(&word),
            Atom::Lifetime(lifetime) => {
                self.write(self.spaced_as_a_word(), &lifetime, Last::Lifetime);
            }
            Atom::Group(delimiter, inside) => self.group(delimiter, inside),
            Atom::Op(operator, _) => self.op(operator),
        }
        self
    }

    fn word(&mut self, word: &str) {
        let last = match Keyword::from_str(word) {
            Ok(keyword) => {
                self.context = self.context.after(keyword);
                keyword.written_last()
            }
            Err(_) => Last::Word,
        };
        self.write(self.spaced_as_a_word(), word, last);
    }

    /// Whether a word or a prefix written now follows a space.
    fn spaced_as_a_word(&self) -> bool {
        !matches!(
            self.last,
            Last::Colons | Last::OpenAngle | Last::Prefix | Last::Joiner | Last::Bang
        )
    }

    /// Whether a path or a qualified path written now starts after a space,
    /// as after a keyword, a lifetime, an operator or a separator.
    fn spaced_as_a_path(&self) -> bool {
        matches!(
            self.last,
            Last::Keyword
                | Last::For
                | Last::Lifetime
                | Last::Binary
                | Last::BinderEnd
                | Last::Separator
        )
    }

    /// Whether what was written last is a value an operator can follow.
    fn after_a_value(&self) -> bool {
        self.context.is_value() && self.follows_a_word()
    }

    /// Whether what was written last is a word, a group or a closing
    /// angle bracket, which no prefix such as `&` or `-` follows in a type
    /// either.
    fn follows_a_word(&self) -> bool {
        matches!(self.last, Last::Word | Last::Group | Last::CloseAngle)
    }

    /// The places of the `<` written that never closed.
    fn open_angles(&self) -> Vec<usize> {
        self.frames.iter().filter_map(Frame::opened_at).collect()
    }

    fn write(&mut self, spaced: bool, text: &str, last: Last) {
        if spaced && self.last != Last::Start {
            self.text.push(' ');
        }
        self.text.push_str(text);
        self.last = last;
    }
}
