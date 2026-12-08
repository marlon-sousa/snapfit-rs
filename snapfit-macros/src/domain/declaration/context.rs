//! Entity: the context a transient's getter takes, `context = <Type>`, as
//! far as a policy compares and checks it. Plays the role of its parent.

use derive_more::Display;
use derive_new::new;
use strum::EnumIs;

use crate::domain::names::TypeName;

/// How the getter takes its context, read from the type's outer reference.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Borrowing {
    /// No outer reference: the getter consumes the value.
    Owned,
    /// `&T`, `&'_ T` or `&'a T`: a reference for a lifetime that an inputs
    /// struct holding it declares.
    Shared,
    /// `&'static T`, which an inputs struct holds with no lifetime of its own.
    SharedStatic,
    /// `&mut T`.
    Exclusive,
}

/// A lifetime a context writes or leaves out, outside `fn` types and the
/// `Fn`, `FnMut` and `FnOnce` forms, other than `'static` and its outer
/// reference's own left out or written `'_`.
#[derive(Display, Debug, Clone, PartialEq, Eq)]
pub(crate) enum StrayLifetime {
    /// A lifetime written with a name, such as `'a`.
    #[display("{_0}")]
    Named(String),
    /// `'_`, written other than on the outer reference.
    #[display("'_")]
    Placeholder,
    /// The lifetime of a `&` other than the outer one, left out.
    #[display("the lifetime left out of an inner reference")]
    LeftOut,
}

/// Whether the context names `Self` anywhere.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelfMention {
    Absent,
    Present,
}

/// `context = <Type>`: what a policy checks about it, and a copy of its
/// type to compare with another context's, the same for two spellings
/// that SPEC.md, §4.C, reads as one.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Context<T> {
    /// A copy of the type, which a policy compares and never reads.
    pub(crate) compared: T,
    /// The type as written, for the words of an error.
    pub(crate) shown: TypeName,
    pub(crate) borrowing: Borrowing,
    /// Each once, in the order first met.
    pub(crate) stray_lifetimes: Vec<StrayLifetime>,
    pub(crate) self_mention: SelfMention,
    /// The context as a plain `&` to the type it borrows, such as `&Address`
    /// for `&'a mut Address`, when it is a reference whose borrowed type
    /// holds no lifetime and no `Self` a policy refuses.
    #[new(default)]
    pub(crate) plain_reference: Option<TypeName>,
}
