//! Adapter: the groups of a type or a value, each written with the
//! context of what it holds. Plays the role of its parent.

use proc_macro2::{Delimiter, TokenStream};

use super::super::atoms::{Atom, atoms};
use super::{Context, Last, Printer, written};

impl Printer {
    pub(super) fn group(&mut self, delimiter: Delimiter, inside: TokenStream) {
        let spaced = match self.last {
            Last::Keyword
            | Last::For
            | Last::Lifetime
            | Last::Separator
            | Last::Binary
            | Last::BinderEnd => true,
            Last::Word | Last::CloseAngle | Last::Group => delimiter == Delimiter::Brace,
            // The never type, as in `-> ! {`, before a body.
            Last::Prefix => delimiter == Delimiter::Brace && self.context.is_type(),
            _ => false,
        };
        let text = match delimiter {
            Delimiter::Brace => braced(written(inside.clone(), self.braced_context(inside))),
            Delimiter::Bracket => format!("[{}]", written(inside, self.bracketed_context())),
            _ => format!("({})", written(inside, self.context.in_parentheses())),
        };
        let before = self.last;
        self.write(spaced, &text, Last::Group);
        if delimiter == Delimiter::Brace {
            self.context = self.context.after_braces(before);
        }
    }

    /// The context inside braces: a macro's input in the context outside,
    /// an item's body, the fields of an enum's variant, which follow its
    /// name among types, a `match`'s arms, or a block.
    fn braced_context(&self, inside: TokenStream) -> Context {
        if let Some(body) = self.context.in_braces() {
            body
        } else if self.context == Context::Type && self.last == Last::Word {
            Context::Type
        } else if self.last == Last::Bang {
            self.context
        } else if atoms(inside).iter().any(Atom::is_an_arrow_of_an_arm) {
            Context::Arms
        } else {
            Context::Expression
        }
    }

    /// The context inside square brackets: an array's element in a type.
    fn bracketed_context(&self) -> Context {
        if self.context.is_value() {
            Context::Expression
        } else {
            Context::ArrayElement
        }
    }
}

/// What braces hold, with a space inside each brace unless they hold
/// nothing.
fn braced(inside: String) -> String {
    if inside.is_empty() {
        "{}".to_owned()
    } else {
        format!("{{ {inside} }}")
    }
}
