//! Error: why a fallible container or a transient's value could not be
//! built, naming the container and the field that failed, and keeping that
//! field's own error.

use std::error::Error;

use thiserror::Error;

#[cfg(test)]
mod tests;

/// The error `try_new()` returns when a singleton marked `fallible = true`
/// fails to build, and `try_get_<field>()` returns when a transient, or a
/// fresh value it receives, fails to build, unless every field of that
/// chain that can fail names its `error`: `try_get_<field>()` then returns
/// the generated `<Container><Field>Error` enum, which converts into this
/// error.
///
/// Its message names the container and the field, and the error the field's
/// constructor, builder or factory returned is kept whole as its
/// [`source`](Error::source), so that it can be logged, or downcast to its
/// own type when it is an error type.
#[derive(Error, Debug)]
#[error("snapfit could not build the field `{field}` of `{container}`")]
#[non_exhaustive]
pub struct BuildError {
    pub(crate) container: &'static str,
    pub(crate) field: &'static str,
    pub(crate) source: Box<dyn Error + Send + Sync>,
}

impl BuildError {
    /// The name of the container that was being built.
    pub fn container(&self) -> &str {
        self.container
    }

    /// The name of the field whose constructor, builder or factory failed.
    pub fn field(&self) -> &str {
        self.field
    }

    /// Takes the field's own error back by value when it is an `E`, and
    /// gives this error back otherwise, as `Box<dyn Error>::downcast` does.
    ///
    /// A `String` or `&str` error is boxed into a private type, so it cannot
    /// be taken back this way; its words remain the
    /// [`source`](Error::source)'s message.
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// #[derive(Debug, thiserror::Error)]
    /// #[error("port {0} is taken")]
    /// pub struct PortTaken(u16);
    ///
    /// pub struct Database;
    ///
    /// impl Database {
    ///     pub fn new() -> Result<Self, PortTaken> {
    ///         Err(PortTaken(5432))
    ///     }
    /// }
    ///
    /// #[snapfit::container]
    /// pub struct App {
    ///     #[singleton(fallible = true)]
    ///     db: Arc<Database>,
    /// }
    ///
    /// let Err(error) = App::try_new() else {
    ///     panic!("the database cannot be built");
    /// };
    /// let error = error.downcast::<std::io::Error>().unwrap_err();
    /// let taken = error.downcast::<PortTaken>().unwrap();
    /// assert_eq!(taken.0, 5432);
    /// ```
    pub fn downcast<E: Error + 'static>(self) -> Result<E, BuildError> {
        match self.source.downcast::<E>() {
            Ok(error) => Ok(*error),
            Err(source) => Err(Self { source, ..self }),
        }
    }
}
