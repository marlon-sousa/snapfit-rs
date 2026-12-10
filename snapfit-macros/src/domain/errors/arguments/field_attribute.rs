//! Error: a field's attribute as an error asks for it to be written. Plays
//! the role of its parent.

use crate::domain::Lifecycle;

/// A field's attribute with its settings in parentheses, or bare when it
/// has none.
pub(super) fn in_parentheses(lifecycle: Lifecycle, settings: &str) -> String {
    match settings {
        "" => format!("#[{lifecycle}]"),
        _ => format!("#[{lifecycle}({settings})]"),
    }
}
