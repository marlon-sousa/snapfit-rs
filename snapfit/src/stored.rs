//! Entity: a container's use of the singletons it stores and of its
//! providers' getters, for the code `#[container]` generates.

/// Implemented by every container, reading each singleton it stores and
/// naming each provider's getter, so that rustc never reports a singleton as
/// never read when only a getter nobody calls reads it, nor a provider
/// nobody asks for as never constructed. Only a trait of another crate keeps
/// that use alive on rustc 1.85, and it needs no `allow(dead_code)`, which a
/// crate's `forbid(dead_code)` refuses.
pub trait Stored {
    fn stored(&self);
}
