//! Adapter: the angle brackets open around a token of a value as written.
//! Plays the role of its parent.

use proc_macro2::TokenTree;
use syn::Token;
use syn::parse::ParseStream;

/// How many angle brackets are open, whether the last token was a `-` or a
/// `>` that closed them all, and whether a comma was passed inside them.
#[derive(Debug, Default)]
pub(in crate::adapters::inbound) struct AngleDepth {
    open: usize,
    after_dash: bool,
    closed_by_last: bool,
    passed_a_comma: bool,
}

impl AngleDepth {
    pub(in crate::adapters::inbound) fn is_closed(&self) -> bool {
        self.open == 0
    }

    /// Whether the tokens passed are a value whose commas all sit inside
    /// angle brackets that its last token closes.
    pub(super) fn ends_the_value(&self) -> bool {
        self.is_closed() && (!self.passed_a_comma || self.closed_by_last)
    }

    /// The next token, until a comma outside a group and these brackets.
    pub(super) fn next_token(&mut self, input: ParseStream<'_>) -> Option<syn::Result<TokenTree>> {
        let ends = input.is_empty() || (self.is_closed() && input.peek(Token![,]));
        (!ends).then(|| input.parse().inspect(|tree| self.pass(tree)))
    }

    /// Counts `tree` in, after the brackets it is inside of.
    pub(in crate::adapters::inbound) fn pass(&mut self, tree: &TokenTree) {
        let punct = match tree {
            TokenTree::Punct(punct) => Some(punct.as_char()),
            _ => None,
        };
        let was_open = !self.is_closed();
        match punct {
            Some('<') => self.open += 1,
            Some('>') if !self.after_dash => self.open = self.open.saturating_sub(1),
            Some(',') if was_open => self.passed_a_comma = true,
            _ => {}
        }
        self.closed_by_last = was_open && self.is_closed();
        self.after_dash = punct == Some('-');
    }
}
