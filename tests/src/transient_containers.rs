//! Containers with transient fields, each built afresh on every get: by
//! `new`, a factory, a named constructor, a builder, `Default`, the
//! container's `leaf_build`, or the implementation a field names, and
//! transients typed through type macros.

pub mod shop;
pub mod tellers;
pub mod through_macros;
pub mod tickets;
