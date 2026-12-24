//! A library whose container's module has a trait every type implements,
//! with a `finish_non_exhaustive` that takes `self`, which rustc would find
//! before the standard library's, and whose container has a transient, whose
//! provider must be shown by the standard library's all the same.

use snapfit::container;

pub trait Finish: Sized {
    fn finish_non_exhaustive(self) -> Option<Self> {
        Some(self)
    }
}

impl<T> Finish for T {}

#[derive(Default)]
pub struct Order;

#[container]
pub struct Shop {
    #[transient(build = default)]
    order: Order,
}
