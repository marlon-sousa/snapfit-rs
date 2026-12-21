//! Adapter: the first of a setting a field attribute may write more than
//! once, read, with each copy written after it refused beside the rest.
//! Plays the role of its parent.

use crate::domain::{Accepted, DomainError, DomainErrors};

/// The value of the first setting written, none when none is, with its
/// refusals, or its errors; the copies written after it are refused once
/// with `repeated`, after each copy's own problems, and none of them stops
/// the rest of the field.
pub(super) fn first_written<Meta, T>(
    written: Vec<Meta>,
    read: impl Fn(Meta) -> Result<Accepted<T>, DomainErrors>,
    repeated: DomainError,
) -> Result<Accepted<Option<T>>, DomainErrors> {
    let mut written = written.into_iter();
    let first = written
        .next()
        .map(&read)
        .transpose()
        .map(Accepted::transposed);
    let copies: Vec<Meta> = written.collect();
    let repeated = (!copies.is_empty()).then_some(repeated);
    let refused = copies
        .into_iter()
        .map(read)
        .flat_map(Accepted::problems)
        .chain(repeated)
        .collect();
    Accepted::beside(first, refused)
}
