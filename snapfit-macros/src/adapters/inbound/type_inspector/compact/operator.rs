//! Adapter: the operators a type or a value is written with, each a
//! punctuation mark or marks written together as one. Plays the role of
//! its parent.

use strum::{AsRefStr, EnumString};

/// A punctuation mark, or marks a person writes together as one operator,
/// such as `::` or `+=`, as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, AsRefStr)]
pub(super) enum Operator {
    #[strum(serialize = "=")]
    Eq,
    #[strum(serialize = "<")]
    Lt,
    #[strum(serialize = ">")]
    Gt,
    #[strum(serialize = "!")]
    Not,
    #[strum(serialize = "~")]
    Tilde,
    #[strum(serialize = "+")]
    Plus,
    #[strum(serialize = "-")]
    Minus,
    #[strum(serialize = "*")]
    Star,
    #[strum(serialize = "/")]
    Slash,
    #[strum(serialize = "%")]
    Percent,
    #[strum(serialize = "^")]
    Caret,
    #[strum(serialize = "&")]
    And,
    #[strum(serialize = "|")]
    Or,
    #[strum(serialize = "@")]
    At,
    #[strum(serialize = ".")]
    Dot,
    #[strum(serialize = ",")]
    Comma,
    #[strum(serialize = ";")]
    Semi,
    #[strum(serialize = ":")]
    Colon,
    #[strum(serialize = "#")]
    Pound,
    #[strum(serialize = "$")]
    Dollar,
    #[strum(serialize = "?")]
    Question,
    #[strum(serialize = "'")]
    Quote,
    #[strum(serialize = "::")]
    PathSep,
    #[strum(serialize = "->")]
    RArrow,
    #[strum(serialize = "=>")]
    FatArrow,
    #[strum(serialize = "==")]
    EqEq,
    #[strum(serialize = "!=")]
    Ne,
    #[strum(serialize = "<=")]
    Le,
    #[strum(serialize = ">=")]
    Ge,
    #[strum(serialize = "&&")]
    AndAnd,
    #[strum(serialize = "||")]
    OrOr,
    #[strum(serialize = "<<")]
    Shl,
    #[strum(serialize = ">>")]
    Shr,
    #[strum(serialize = "..")]
    DotDot,
    #[strum(serialize = "...")]
    DotDotDot,
    #[strum(serialize = "..=")]
    DotDotEq,
    #[strum(serialize = "+=")]
    PlusEq,
    #[strum(serialize = "-=")]
    MinusEq,
    #[strum(serialize = "*=")]
    StarEq,
    #[strum(serialize = "/=")]
    SlashEq,
    #[strum(serialize = "%=")]
    PercentEq,
    #[strum(serialize = "^=")]
    CaretEq,
    #[strum(serialize = "&=")]
    AndEq,
    #[strum(serialize = "|=")]
    OrEq,
    #[strum(serialize = "<<=")]
    ShlEq,
    #[strum(serialize = ">>=")]
    ShrEq,
}

impl Operator {
    /// The marks of an operator that starts with an angle bracket, which
    /// may instead open or close generic arguments, such as the `>>` of
    /// `Vec<Vec<u8>>`; none for any other operator.
    pub(super) fn angle_marks(self) -> &'static [Operator] {
        match self {
            Self::Shl => &[Self::Lt, Self::Lt],
            Self::ShlEq => &[Self::Lt, Self::Lt, Self::Eq],
            Self::Le => &[Self::Lt, Self::Eq],
            Self::Shr => &[Self::Gt, Self::Gt],
            Self::ShrEq => &[Self::Gt, Self::Gt, Self::Eq],
            Self::Ge => &[Self::Gt, Self::Eq],
            _ => &[],
        }
    }

    /// Whether the operator also joins the parts of a type, as the `+` of
    /// `dyn Db + Send`, the `=` of `Iterator<Item = u8>` and the `->` of
    /// `fn() -> u8` do, rather than only values.
    pub(super) fn joins_types(self) -> bool {
        matches!(self, Self::Plus | Self::Eq | Self::RArrow)
    }
}
