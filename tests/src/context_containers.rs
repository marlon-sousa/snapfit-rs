//! Containers with transients whose getters take a context, the value a
//! caller knows when it asks: owned or borrowed, handed to a factory,
//! passed on by a transient built another way, or dropped by a leaf.

pub mod callbacks;
pub mod queries;
pub mod reports;
pub mod written_by_a_macro;
