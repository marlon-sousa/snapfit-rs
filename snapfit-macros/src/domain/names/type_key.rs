//! Entity: a type as snapfit compares it with another, spelt as
//! rustc reads it, so that `r#Memory` and `Memory` are one type.

use derive_new::new;

use super::spelling::without_self_paths;

/// A type spelt with every raw identifier written plain, and with
/// parentheses around a trait object of several bounds and around no other
/// type, the only thing a policy compares types by. The words of an error
/// quote the type as the user wrote it, from its
/// [`TypeName`](super::TypeName), instead.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct TypeKey {
    #[new(into)]
    plain: String,
}

impl TypeKey {
    /// The key without each `self::` that starts a path: both spellings name
    /// one type, except inside a function that declares a type of the same
    /// name, which the generated code checks.
    pub(crate) fn without_self_paths(&self) -> String {
        without_self_paths(&self.plain)
    }
}

#[cfg(test)]
mod tests;
