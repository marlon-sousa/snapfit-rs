//! Adapter: sorts the container's dispatch attributes into declarations and
//! extensions, reading each one's word once. Plays the role of its parent.

use derive_new::new;
use itertools::{Either, Itertools};

use crate::adapters::syntax::attribute_word;
use crate::domain::DispatchAttributeKind;

pub(super) type Placed<'a> = (usize, &'a syn::Attribute);

/// The declarations and the extensions, each with its position among the
/// attributes of either kind, which the diagnostics count the same way.
#[derive(new)]
pub(super) struct ByKind<'a> {
    pub(super) declarations: Vec<Placed<'a>>,
    pub(super) extensions: Vec<Placed<'a>>,
}

/// A dispatch attribute, with the word it is written with.
#[derive(new)]
struct Worded<'a> {
    kind: DispatchAttributeKind,
    attr: &'a syn::Attribute,
}

pub(super) fn by_kind(attrs: &[syn::Attribute]) -> ByKind<'_> {
    let (declarations, extensions) = attrs
        .iter()
        .filter_map(worded)
        .enumerate()
        .partition_map(placed_by_kind);
    ByKind::new(declarations, extensions)
}

fn worded(attr: &syn::Attribute) -> Option<Worded<'_>> {
    attribute_word(attr).map(|kind| Worded::new(kind, attr))
}

fn placed_by_kind((index, worded): (usize, Worded<'_>)) -> Either<Placed<'_>, Placed<'_>> {
    let placed = (index, worded.attr);
    match worded.kind {
        DispatchAttributeKind::Declaration => Either::Left(placed),
        DispatchAttributeKind::Extension => Either::Right(placed),
    }
}
