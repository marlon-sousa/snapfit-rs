//! A library whose container's module has unit structs named `error`,
//! `formatter` and `f`, holding a transient that names its error and a
//! singleton that takes a transient's provider, none of which may clash with
//! the code snapfit writes.
#![allow(non_camel_case_types)]

use std::fmt;
use std::sync::Arc;
use snapfit::container;

struct error;
struct formatter;
struct f;

#[derive(Debug)]
struct OpenFailed;

impl fmt::Display for OpenFailed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the session did not open")
    }
}

impl std::error::Error for OpenFailed {}

struct Session;

impl Session {
    fn open() -> Result<Self, OpenFailed> {
        let _ = (error, formatter, f);
        Ok(Self)
    }
}

#[derive(Default)]
struct Cart;

struct Checkout;

impl Checkout {
    fn new(_carts: CounterCartProvider) -> Self {
        Self
    }
}

#[container]
struct Counter {
    #[transient(fallible = true, error = OpenFailed, build = constructor(open))]
    session: Session,

    #[transient(build = default)]
    cart: Cart,

    #[singleton(deps = [cart])]
    checkout: Arc<Checkout>,
}

/// Opens a session, and shows the provider of carts.
pub fn open_counter() -> bool {
    let counter = Counter::new();
    let _ = (counter.get_checkout(), counter.get_cart());
    counter.try_get_session().is_ok() && !format!("{:?}", counter.get_cart_provider()).is_empty()
}
