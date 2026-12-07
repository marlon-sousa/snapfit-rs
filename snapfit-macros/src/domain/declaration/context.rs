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
    #[display("the one left out of an inner &")]
    LeftOut,
}

/// Whether the context names `Self` anywhere.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelfMention {
    Absent,
    Present,
}

/// Whether generated code can name the context's type.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Naming {
    Nameable,
    /// `impl Trait` or `_` somewhere in it leaves a type for the compiler to infer.
    Inferred,
}

/// `context = <Type>`: the type for a policy to compare with another
/// context's, which two spellings of one type read the same way give the
/// same value, and what a policy checks about it.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Context<T> {
    /// The type, compared and never read.
    pub(crate) compared: T,
    /// The type as written, for the words of an error.
    pub(crate) shown: TypeName,
    pub(crate) borrowing: Borrowing,
    /// In the order written.
    pub(crate) stray_lifetimes: Vec<StrayLifetime>,
    pub(crate) self_mention: SelfMention,
    pub(crate) naming: Naming,
}
