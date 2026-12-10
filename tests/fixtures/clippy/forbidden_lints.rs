//! A crate that forbids the lints snapfit's generated items could trip,
//! holding a container whose own names pass them: a field that names its
//! error, a transient named with a leading underscore, a singleton no getter
//! is called for, and a field of a dispatched trait with a supertrait.

#![forbid(dead_code, non_snake_case, non_camel_case_types, deprecated)]

use std::sync::Arc;

#[snapfit::static_dispatch]
pub trait Base {
    fn base(&self) -> u8 {
        0
    }
}

#[snapfit::static_dispatch]
pub trait Named: Send + Sync + Base {
    fn name(&self) -> String;
}

#[derive(Clone)]
pub struct Plain;

impl Plain {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}

impl Base for Plain {}

impl Named for Plain {
    fn name(&self) -> String {
        String::from("plain")
    }
}

#[derive(Debug)]
pub struct Closed;

impl std::fmt::Display for Closed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the shop is closed")
    }
}

impl std::error::Error for Closed {}

#[derive(Default)]
pub struct Config;

pub struct Session;

impl Session {
    pub fn new(_config: Arc<Config>) -> Result<Self, Closed> {
        Ok(Self)
    }
}

#[derive(Default)]
pub struct Cache;

#[snapfit::container(field_defaults(leaf_build = default))]
#[static_dispatch_for(Named as Names)]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,

    #[singleton(implementation = Plain)]
    names: Arc<Names>,

    #[transient(deps = [config], fallible = true, error = Closed)]
    session: Session,

    #[transient]
    _cache: Cache,
}

/// Opens a session.
pub fn open() -> bool {
    Shop::new().try_get_session().is_ok()
}
