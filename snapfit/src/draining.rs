//! Entity: what the builds of a concurrent build share while it drains:
//! the first failure, kept once, whose being kept stops every build that
//! has not started, and the marker of a build that gave back no value.

use std::marker::PhantomData;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// The first failure of one concurrent build, kept once.
#[derive(Debug)]
pub struct Draining<E> {
    first_failure: OnceLock<E>,
}

/// What a build gives back when it gave no value: it failed, or did not
/// start because another had. Only a `Draining<E>` makes one, once it keeps
/// a failure, so that a marker proves a failure kept by a `Draining` of the
/// same error; no other crate can make one:
///
/// ```compile_fail,E0423
/// let stopped = snapfit::__private::Stopped::<snapfit::BuildError>(std::marker::PhantomData);
/// ```
///
/// It holds only `fn() -> E`, so it is `Send` and `Sync` whatever `E` is.
pub struct Stopped<E>(PhantomData<fn() -> E>);

// Written by hand: `derive(Clone, Copy)` would ask the same of `E`, which a
// marker that holds no `E` does not need.
impl<E> Clone for Stopped<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E> Copy for Stopped<E> {}

impl<E> Stopped<E> {
    fn new() -> Self {
        Self(PhantomData)
    }
}

// Written by hand: `derive(Default)` would ask `E: Default`, which no error is.
impl<E> Default for Draining<E> {
    fn default() -> Self {
        Self {
            first_failure: OnceLock::new(),
        }
    }
}

impl<E> Draining<E> {
    /// `Stopped` when a build has failed, so that the build asking does not start.
    pub fn stopped(&self) -> Option<Stopped<E>> {
        self.first_failure.get().is_some().then(Stopped::new)
    }

    /// Keeps `error` when no build failed before it, which stops every build
    /// that has not started.
    pub fn fail(&self, error: E) -> Stopped<E> {
        // A failure kept already is the first; `error` is dropped.
        let _ = self.first_failure.set(error);
        Stopped::new()
    }

    /// The value every build gave, or the first failure when one failed.
    /// `built` holds only this `Draining`'s markers.
    #[expect(
        clippy::unreachable,
        reason = "only a Draining that keeps a failure makes a Stopped, and the generated code gives each Draining only its own, so this Draining always keeps a failure when it is given a Stopped"
    )]
    pub fn finish<T>(self, built: Result<T, Stopped<E>>) -> Result<T, E> {
        match (built, self.first_failure.into_inner()) {
            (_, Some(error)) => Err(error),
            (Ok(value), None) => Ok(value),
            (Err(_), None) => unreachable!(
                "a build gave back Stopped with no failure kept, though only a Draining that keeps one makes a Stopped, and the generated code gives each Draining only its own"
            ),
        }
    }
}
