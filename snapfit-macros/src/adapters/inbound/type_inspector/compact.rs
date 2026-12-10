//! Adapter: a type or a value as written, for a message to quote. Plays
//! the role of its parent.

use proc_macro2::TokenStream;

/// The tokens as the user would write them, such as `Arc<dyn Db + Send>`
/// or `::db::Pool`, rather than with a space between every two.
pub(in crate::adapters::inbound) fn compact_type_tokens(tokens: TokenStream) -> String {
    let written = tokens.to_string();
    let mut segments = written.split(" :: ");
    let first = segments.next().unwrap_or_default().to_owned();
    let mut text = segments
        .fold(first, joined_at_colons)
        .replace(":: ", "::")
        .replace(" < ", "<")
        .replace(" <", "<")
        .replace("< ", "<")
        .replace(" ,", ",")
        .replace(" ; ", "; ")
        .replace("& ", "&")
        .replace("* ", "*")
        .replace("( ", "(")
        .replace(" )", ")");
    while text.contains(" >") {
        text = text.replace(" >", ">");
    }
    let mut pieces = text.trim().split(" (");
    let first = pieces.next().unwrap_or_default().to_owned();
    pieces.fold(first, joined_at_parenthesis)
}

/// `before` and `after`, joined at a `(` the space before which is kept
/// only after a comma, an arrow, `=`, a lifetime, `mut` or `const`, so that
/// `Fn (u8)` reads `Fn(u8)` and `&'a (u8, u16)` keeps its space.
fn joined_at_parenthesis(before: String, after: &str) -> String {
    let word = before.rsplit(' ').next().unwrap_or_default();
    let bare = word.trim_start_matches(['&', '*']);
    let keeps_space = bare.starts_with('\'')
        || word.ends_with([',', '='])
        || word.ends_with("->")
        || matches!(bare, "mut" | "const");
    let parenthesis = if keeps_space { " (" } else { "(" };
    before + parenthesis + after
}

/// `before` and `after`, joined at a `::` that keeps the space before it
/// when it starts a path from the root, as after a comma, a lifetime, an
/// arrow, `dyn` or a `for<'a>` binder, rather than separating two of its
/// segments.
fn joined_at_colons(before: String, after: &str) -> String {
    let word = before.rsplit(' ').next().unwrap_or_default();
    let ends_a_segment = !word.trim_start_matches(['&', '*']).starts_with('\'')
        && !word.ends_with("->")
        && word.ends_with(|end: char| end.is_alphanumeric() || end == '_' || end == '>');
    let colons = if ends_a_segment && !is_keyword_before_a_type(word) && !ends_a_binder(&before) {
        "::"
    } else {
        " ::"
    };
    before + colons + after
}

/// A keyword a type can follow, such as `dyn` in `dyn ::db::Store`.
fn is_keyword_before_a_type(word: &str) -> bool {
    matches!(
        word.trim_start_matches(['&', '*', '(', '<']),
        "dyn" | "impl" | "mut" | "const" | "as"
    )
}

/// Whether `text` ends with the `>` that closes a higher-ranked binder,
/// such as `for<'a>`, which only lifetimes fill, so no `>` inside it
/// belongs to anything else.
fn ends_a_binder(text: &str) -> bool {
    text.trim_end()
        .strip_suffix('>')
        .and_then(|inside| inside.rsplit_once('<'))
        .is_some_and(is_a_binder)
}

/// Whether `before` ends with `for` and `lifetimes`, what follows its `<`,
/// holds no `>` of its own.
fn is_a_binder((before, lifetimes): (&str, &str)) -> bool {
    !lifetimes.contains('>') && before.split_whitespace().next_back() == Some("for")
}

#[cfg(test)]
mod tests;
