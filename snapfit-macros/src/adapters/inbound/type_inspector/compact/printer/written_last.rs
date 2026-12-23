//! Adapter: what a printer wrote last, and what a later `>` or `|` would
//! close. Plays the role of its parent.

use strum::EnumIs;

use super::Context;

/// What was written last, which decides the space before what follows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Last {
    Start,
    Word,
    /// A keyword a type or a value follows, such as `dyn`, `mut`, `as` or
    /// `if`.
    Keyword,
    /// `for`, whose `<` starts a binder.
    For,
    Lifetime,
    /// A comma, a semicolon or a single colon.
    Separator,
    Colons,
    OpenAngle,
    CloseAngle,
    /// The `>` that ends a binder such as `for<'a>`.
    BinderEnd,
    Binary,
    Prefix,
    /// `.` or a range's `..`, with no space after it.
    Joiner,
    /// A macro's `!`, which its brackets follow with no space.
    Bang,
    Group,
}

/// What a `>` or a `|` would close.
#[derive(EnumIs)]
pub(super) enum Frame {
    /// Generic arguments or a qualified path: what its `>` leaves written
    /// last, the context it closes back to, and the place of its `<`.
    Angle {
        closes_as: Last,
        outer: Context,
        opened_at: usize,
    },
    /// A closure's parameters, and the context they close back to.
    ClosureParameters { outer: Context },
}

/// What a type's print reads as, which an operator only a value has, such
/// as the `&&` of `a < b && c > d`, makes a value.
#[derive(Clone, Copy, EnumIs)]
pub(super) enum Reads {
    AsATypeCould,
    AsOnlyAValueCould,
}

impl Frame {
    /// The place of the `<` an angle frame opened at.
    pub(super) fn opened_at(&self) -> Option<usize> {
        match self {
            Self::Angle { opened_at, .. } => Some(*opened_at),
            Self::ClosureParameters { .. } => None,
        }
    }
}
