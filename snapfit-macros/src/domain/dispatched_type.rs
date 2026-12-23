//! Entity: a type a container dispatches statically, as `static_dispatch_for`
//! declares it and `extend_static_dispatch` adds to it, and the list of
//! implementations it holds once planned.
//!
//! `S` is the syntax of a declaration, and `T` that of each type a field or a
//! list names, which the domain carries without reading.

use derive_new::new;
use strum::EnumIs;

use crate::domain::names::{TypeKey, TypeName};

/// Where a `static_dispatch_for` or an `extend_static_dispatch` is among the
/// container's attributes of either kind, in the order they are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AttributePosition(pub(crate) usize);

/// One implementation a dispatched type may hold, named by how it is
/// written, and compared with the others by its key.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant<T> {
    pub(crate) name: TypeName,
    pub(crate) key: TypeKey,
    pub(crate) syntax: T,
}

/// `static_dispatch_for(<Trait> as <Name>)`.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DispatchedTypeDeclaration<S> {
    pub(crate) name: TypeName,
    pub(crate) position: AttributePosition,
    pub(crate) syntax: S,
}

/// `extend_static_dispatch(<Name>, [...])`.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DispatchExtension<T> {
    pub(crate) name: TypeName,
    pub(crate) position: AttributePosition,
    pub(crate) variants: Vec<Variant<T>>,
}

/// An implementation named twice that a dispatched type holds once: the
/// naming it holds, and the other, spelled otherwise, such as `self::Mock`
/// beside `Mock`, or the same.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Respelling<T> {
    pub(crate) kept: T,
    pub(crate) written: T,
}

/// A dispatched type and every implementation it holds, in order, each once,
/// with every other naming of one of them.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DispatchedTypePlan<S, T> {
    pub(crate) syntax: S,
    pub(crate) first: Variant<T>,
    pub(crate) rest: Vec<Variant<T>>,
    /// Each implementation named again, spelled otherwise, which the generated
    /// code checks is the same type.
    #[new(default)]
    pub(crate) respelled: Vec<Respelling<T>>,
    /// Each implementation named again as it is held, which needs no check of
    /// its type, though what names it may set it apart in its syntax, such as
    /// the allows of its field.
    #[new(default)]
    pub(crate) repeated: Vec<Respelling<T>>,
}

/// How the type a field's value has, once the field's own `Arc` is set
/// aside, is written, so that a policy can tell a declared name.
#[derive(EnumIs, Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum WrittenType {
    /// A single name with no arguments, such as `Db`.
    Name(TypeName),
    /// A path of several segments whose last has no arguments, such as
    /// `crate::shop::Db`, with its last segment and the path as written.
    Path { last: TypeName, written: String },
    #[default]
    Other,
}

impl WrittenType {
    /// Whether the type is the single name given.
    pub(crate) fn is_written_as(&self, name: &TypeName) -> bool {
        matches!(self, Self::Name(written) if written == name)
    }
}

/// The alias a refused container still writes for a type it declares, so
/// that its struct, kept as written, still names it: with the
/// implementations it holds, or, when it holds none, as a placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DispatchedTypeFallback<S, T> {
    Planned(DispatchedTypePlan<S, T>),
    Unplanned(S),
}

/// Whether a field holds a type its container dispatches statically.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Dispatch {
    #[default]
    None,
    Static,
}
