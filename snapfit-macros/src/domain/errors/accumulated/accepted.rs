//! Error: a value read, with the problems found that leave it usable. Plays
//! the role of its parent.

use derive_new::new;

use super::{DomainError, DomainErrors};

/// A value read, with the problems found that leave it usable, such as a
/// setting written again whose first copy is kept; they are reported beside
/// every problem the later checks of the value find.
#[derive(new, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Accepted<T> {
    pub(crate) value: T,
    pub(crate) refused: Vec<DomainError>,
}

impl<T> Accepted<T> {
    /// The value of `result`, with `refused`, or every error: the result's,
    /// then `refused`.
    pub(crate) fn of(
        result: Result<T, DomainErrors>,
        refused: Vec<DomainError>,
    ) -> Result<Self, DomainErrors> {
        match result {
            Ok(value) => Ok(Self::new(value, refused)),
            Err(errors) => Err(followed_by(errors, refused)),
        }
    }

    /// The value of `result`, with `refusal`, or every error: `refusal`,
    /// such as of the brackets the value was written in, then the result's.
    pub(crate) fn after(
        refusal: Option<DomainError>,
        result: Result<T, DomainErrors>,
    ) -> Result<Self, DomainErrors> {
        match (refusal, result) {
            (refusal, Ok(value)) => Ok(Self::new(value, refusal.into_iter().collect())),
            (None, Err(errors)) => Err(errors),
            (Some(refusal), Err(errors)) => {
                Err(DomainErrors::new(refusal, errors.into_iter().collect()))
            }
        }
    }

    /// `make` given both values, with the refusals of both, or every error
    /// and refusal of both, the first's before the second's.
    pub(crate) fn join<A, B>(
        first: Result<Accepted<A>, DomainErrors>,
        second: Result<Accepted<B>, DomainErrors>,
        make: impl FnOnce(A, B) -> T,
    ) -> Result<Self, DomainErrors> {
        let (first, mut refused) = apart(first);
        let (second, more) = apart(second);
        refused.extend(more);
        Self::of(DomainErrors::join(first, second, make), refused)
    }

    /// What `read` gives, with `refused` beside its own refusals, or every
    /// error: the read's, then `refused`.
    pub(crate) fn beside(
        read: Result<Self, DomainErrors>,
        refused: Vec<DomainError>,
    ) -> Result<Self, DomainErrors> {
        match read {
            Ok(Self {
                value,
                refused: own,
            }) => Ok(Self::new(value, own.into_iter().chain(refused).collect())),
            Err(errors) => Err(followed_by(errors, refused)),
        }
    }

    /// Every problem found: the refusals, when the value was read, or the
    /// errors, when it was not.
    pub(crate) fn problems(read: Result<Self, DomainErrors>) -> Vec<DomainError> {
        match read {
            Ok(Self { refused, .. }) => refused,
            Err(errors) => errors.into_iter().collect(),
        }
    }

    /// Every problem of `read`, followed by `error`, a problem that keeps
    /// the value from being used.
    pub(crate) fn blocked_by(read: Result<Self, DomainErrors>, error: DomainError) -> DomainErrors {
        match DomainErrors::check(Self::problems(read)) {
            Ok(()) => error.into(),
            Err(errors) => followed_by(errors, vec![error]),
        }
    }

    /// The value, setting the refusals aside, such as for a part read only
    /// to quiet the compiler's errors about it.
    pub(crate) fn into_value(self) -> T {
        self.value
    }

    /// The value and the refusals, apart, such as to gather the refusals of
    /// several values read.
    pub(crate) fn into_parts(self) -> (T, Vec<DomainError>) {
        (self.value, self.refused)
    }

    /// The value, when nothing was refused, or every refusal.
    pub(crate) fn finish(self) -> Result<T, DomainErrors> {
        DomainErrors::check(self.refused)?;
        Ok(self.value)
    }
}

impl<T> Accepted<Option<T>> {
    /// The value read, if any, with its refusals, or none with none.
    pub(crate) fn transposed(read: Option<Accepted<T>>) -> Self {
        match read {
            Some(Accepted { value, refused }) => Self::new(Some(value), refused),
            None => Self::new(None, Vec::new()),
        }
    }
}

/// The value read, or the errors, and the refusals beside it, apart.
fn apart<T>(
    read: Result<Accepted<T>, DomainErrors>,
) -> (Result<T, DomainErrors>, Vec<DomainError>) {
    match read {
        Ok(Accepted { value, refused }) => (Ok(value), refused),
        Err(errors) => (Err(errors), Vec::new()),
    }
}

fn followed_by(mut errors: DomainErrors, refused: Vec<DomainError>) -> DomainErrors {
    errors.rest.extend(refused);
    errors
}

#[cfg(test)]
mod tests;
