//! Adapter: a type or a value as written, for a message to quote. Plays
//! the role of its parent.

use proc_macro2::TokenStream;

/// The tokens as the user would write them, such as `Arc<dyn Db + Send>`,
/// `::db::Pool` or `Iterator<Item: Clone>`, rather than with a space
/// between every two.
pub(in crate::adapters::inbound) fn compact_type_tokens(tokens: TokenStream) -> String {
    let written = tokens.to_string();
    let mut segments = written.split(" :: ");
    let first = segments.next().unwrap_or_default().to_owned();
    let mut text = segments
        .fold(first, joined_at_colons)
        .replace(":: ", "::")
        .replace(" : ", ": ")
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
    ["(", "<"]
        .into_iter()
        .fold(text.trim().to_owned(), joined_at)
}

/// `text` with the space before each `opening` taken out, except where it
/// starts a type of its own, so that `Fn (u8)` reads `Fn(u8)` and
/// `Vec <u8>` reads `Vec<u8>`, while `&'a (u8, u16)` and `(u8, <A as B>::C)`
/// keep theirs.
fn joined_at(text: String, opening: &str) -> String {
    let separator = format!(" {opening}");
    let mut pieces = text.split(&separator);
    let first = pieces.next().unwrap_or_default().to_owned();
    pieces.fold(first, |before, after| opened(before, opening, after))
}

/// `before` and `after`, joined at `opening`, with a space before it only
/// where it starts a type of its own.
fn opened(before: String, opening: &str, after: &str) -> String {
    let space = if starts_a_type_after(&before) {
        " "
    } else {
        ""
    };
    before + space + opening + after
}

/// Whether what follows `before` starts a type of its own, as after a
/// comma, a semicolon, a single colon, an opening brace, an arrow, `=`,
/// `+`, a lifetime, `mut`, `const`, `dyn`, `impl` or `as`, also right
/// inside a group, as in `Vec<&'a <A as B>::C>`.
fn starts_a_type_after(before: &str) -> bool {
    let word = before.rsplit(' ').next().unwrap_or_default();
    let inner = word.rsplit(['(', '<', '[']).next().unwrap_or_default();
    let bare = inner.trim_start_matches(['&', '*']);
    bare.starts_with('\'')
        || word.ends_with([',', ';', '{', '=', '+'])
        || word.ends_with("->")
        || (word.ends_with(':') && !word.ends_with("::"))
        || matches!(bare, "mut" | "const" | "dyn" | "impl" | "as")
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
