//! A crate that forbids `deprecated` and dispatches a trait with a
//! deprecated method, whose forwarding method allows `deprecated`, which
//! the forbid refuses.

#![forbid(deprecated)]

#[snapfit::static_dispatch]
pub trait Named: Send + Sync {
    #[deprecated = "use name"]
    fn old_name(&self) -> String {
        String::new()
    }

    fn name(&self) -> String;
}
