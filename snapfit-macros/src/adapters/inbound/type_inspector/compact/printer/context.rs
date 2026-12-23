//! Adapter: whether the tokens at one level of a group are a type or a
//! value. Plays the role of its parent.

use super::super::operator::Operator;
use super::Last;
use super::keyword::Keyword;

/// What the tokens at one level are, which decides what a `<`, a `&` or a
/// `*` is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Context {
    /// A type, where `<` opens generic arguments and `&` starts a
    /// reference.
    Type,
    /// What square brackets in a type hold: an array's element, before
    /// the `;` that starts its length, or a list refused as a type.
    ArrayElement,
    /// An expression, such as an array's length or a const block, where
    /// generics need `::<` and `<` and `&` can be operators.
    Expression,
    /// The arms of a `match`, an expression where a `|` before a pattern
    /// separates it from another rather than starting a closure.
    Arms,
    /// The value of a `match`'s arm, after its `=>`, which a comma ends.
    ArmValue,
    /// The type after `as` in an expression, which an operator ends.
    Cast,
    /// What a `let`, a `const` or a `static` binds, whose `:` starts its
    /// type and whose `=` starts its value.
    Binding,
    /// The type of a `let`, a `const` or a `static`, which its `=` or its
    /// `;` ends.
    Annotation,
    /// The return type of a closure, after its `->`, which its braces end.
    ReturnType,
    /// The header of an item, such as `fn f<T>(x: T) -> u8` or `struct S`,
    /// written as a type, which its `;` ends, or its braces, which hold
    /// the body.
    Item(Body),
}

/// What the braces of an item hold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Body {
    /// The fields or the variants of a `struct` or an `enum`.
    Fields,
    /// The statements of a `fn` or the items of an `impl`, a `trait` or a
    /// `mod`.
    Block,
}

impl Context {
    pub(super) fn is_type(self) -> bool {
        !self.is_value()
    }

    /// Whether the tokens are a value, where `<` may compare.
    pub(super) fn is_value(self) -> bool {
        matches!(
            self,
            Self::Expression | Self::Arms | Self::ArmValue | Self::Binding
        )
    }

    /// Whether a `|` that follows no value starts a closure's parameters
    /// rather than, as in the arms of a `match`, a pattern.
    pub(super) fn opens_closures(self) -> bool {
        self.is_value() && self != Self::Arms
    }

    /// The context inside parentheses written at this level.
    pub(super) fn in_parentheses(self) -> Self {
        if self.is_value() {
            Self::Expression
        } else {
            Self::Type
        }
    }

    /// The context inside braces written at this level, if this level
    /// decides it, as an item's header does for its body.
    pub(super) fn in_braces(self) -> Option<Self> {
        match self {
            Self::Item(Body::Fields) => Some(Self::Type),
            Self::Item(Body::Block) | Self::ReturnType => Some(Self::Expression),
            _ => None,
        }
    }

    /// The context after braces written at this level after `before`: an
    /// item and a closure's return type end with their body, and a `const`
    /// with its block, which follows its keyword, unlike the braces of a
    /// pattern such as `let S { a }: S`.
    pub(super) fn after_braces(self, before: Last) -> Self {
        match (self, before) {
            (Self::Item(_) | Self::ReturnType, _) | (Self::Binding, Last::Keyword) => {
                Self::Expression
            }
            _ => self,
        }
    }

    /// The context `keyword` starts, such as the type after `as` or the
    /// header of an item, in a value.
    pub(super) fn after(self, keyword: Keyword) -> Self {
        match (self.is_value(), keyword) {
            (false, _) => self,
            (true, Keyword::As) => Self::Cast,
            (true, Keyword::Let | Keyword::Const | Keyword::Static) => Self::Binding,
            (true, Keyword::Struct | Keyword::Enum) => Self::Item(Body::Fields),
            (true, Keyword::Fn | Keyword::Impl | Keyword::Trait | Keyword::Type | Keyword::Mod) => {
                Self::Item(Body::Block)
            }
            (true, _) => self,
        }
    }

    /// The context `operator` leaves, written at this level: it ends the
    /// type after `as` unless it belongs to it, as a path's `::`, its
    /// generic arguments' brackets or a function pointer's `->` do, ends
    /// an array type's element, a binding's type or an item's header, or
    /// starts or ends an arm's value, or, as a `->` in a value, starts a
    /// closure's return type.
    pub(super) fn at(self, operator: Operator) -> Self {
        match (self, operator) {
            (Self::Cast, Operator::PathSep | Operator::Lt | Operator::Gt | Operator::RArrow) => {
                self
            }
            (Self::Cast, _) => Self::Expression,
            (Self::ArrayElement | Self::Item(_), Operator::Semi) => Self::Expression,
            (Self::Binding | Self::Annotation, Operator::Eq | Operator::Semi) => Self::Expression,
            (Self::Binding, Operator::Colon) => Self::Annotation,
            (Self::Arms, Operator::FatArrow) => Self::ArmValue,
            (Self::Expression | Self::ArmValue, Operator::RArrow) => Self::ReturnType,
            (Self::ArmValue, Operator::Comma) => Self::Arms,
            _ => self,
        }
    }
}
