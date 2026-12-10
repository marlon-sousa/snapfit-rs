//! Entity: a container's use of the singletons it stores and of its
//! transients' and providers' getters, for the code `#[container]` generates.

/// Implemented by every container, reading each singleton it stores and
/// naming each transient's getter and each provider's getter, so that rustc
/// reports none of a container's generated code as dead.
pub trait Stored {
    fn stored(&self);
}
