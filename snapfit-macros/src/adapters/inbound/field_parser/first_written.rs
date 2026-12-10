//! Adapter: the first of a setting a field attribute may write more than
//! once, read, with each copy written after it refused beside the rest.
//! Plays the role of its parent.

use crate::domain::{Accepted, DomainError, DomainErrors};

/// The value of the first setting written, none when none is, or its
/// errors; the copies written after it are refused once with `repeated`,
/// after each copy's own errors, and none of them stops the rest of the
/// field.
pub(super) fn first_written<Meta, T>(
    written: Vec<Meta>,
    read: impl Fn(Meta) -> Result<T, DomainErrors>,
    repeated: DomainError,
) -> Result<Accepted<Option<T>>, DomainErrors> {
    let mut written = written.into_iter();
    let first = written.next().map(&read).transpose();
    let copies: Vec<Meta> = written.collect();
    let repeated = (!copies.is_empty()).then_some(repeated);
    let refused = copies
        .into_iter()
        .map(read)
        .filter_map(Result::err)
        .flatten()
        .chain(repeated)
        .collect();
    Accepted::of(first, refused)
}
