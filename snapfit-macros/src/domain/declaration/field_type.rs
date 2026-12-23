//! Entity: what a field's type is, and which type the container builds for
//! it. Plays the role of its parent.

use strum::EnumIs;

use crate::domain::dispatched_type::Variant;

#[cfg(test)]
mod tests;

/// What the field's type is, as far as building it goes.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TypeShape {
    #[default]
    Value,
    /// `Arc<T>`, whose `T` is the type the constructor belongs to.
    Arc,
    /// `Arc<dyn Trait>`, which holds the value of the implementation the
    /// field names.
    ArcTraitObject,
    /// Any other type whose value is a trait object, which has no
    /// constructor of its own.
    TraitObject,
    /// A value that keeps a trait object deeper in its type arguments, such
    /// as behind a pointer of its own, which its constructor takes.
    KeepsTraitObject,
    /// `Arc<T>` whose `T` keeps a trait object deeper in its type arguments.
    ArcKeepsTraitObject,
}

/// How a field's type is written, as far as copies of it go.
#[derive(EnumIs, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum TypeSpelling {
    /// Written out: every copy names the same type at the same place.
    #[default]
    Written,
    /// Holding a type macro, such as `session_type!()`, which every copy
    /// expands again, in an expansion of its own, and no `impl Trait` that
    /// can be seen outside a macro's own tokens.
    ThroughMacro,
    /// Holding an `impl Trait`, or written `_`, which no `let` or closure
    /// may name as its type.
    Unnameable,
}

/// Which type the container builds a field's value as.
#[derive(EnumIs, Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum Implementation<T> {
    /// The field's own type, or `T` when the field holds `Arc<T>`.
    #[default]
    OfField,
    /// The type of `implementation = ...`, whose value the field's trait
    /// object, or its dispatched type, holds, and how that type is written.
    Named {
        variant: Variant<T>,
        spelling: TypeSpelling,
    },
    /// The types of `implementations = [...]`, which a factory may return as
    /// the field's dispatched type.
    Listed(Vec<Variant<T>>),
}

impl<T> Implementation<T> {
    /// How the type the field's call builds is written: as the type
    /// `implementation` names, when it names one, and else as the field's
    /// own type, written as `own`.
    pub(crate) fn built_spelling(&self, own: TypeSpelling) -> TypeSpelling {
        match self {
            Self::Named { spelling, .. } => *spelling,
            Self::OfField | Self::Listed(_) => own,
        }
    }

    /// The types the field names, which its dispatched type holds.
    pub(crate) fn variants(&self) -> &[Variant<T>] {
        match self {
            Self::OfField => &[],
            Self::Named { variant, .. } => std::slice::from_ref(variant),
            Self::Listed(variants) => variants,
        }
    }
}
