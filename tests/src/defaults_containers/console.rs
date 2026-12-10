//! A console whose fields can fail by default, with a transient session that
//! names its own error and so takes no `fallible` of its own.

use std::fmt;

use snapfit::container;

#[derive(Debug, PartialEq, Eq)]
pub struct Locked;

impl fmt::Display for Locked {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the console is locked")
    }
}

impl std::error::Error for Locked {}

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, Locked> {
        Err(Locked)
    }
}

#[container(field_defaults(fallible = true))]
pub struct Console {
    #[transient(error = Locked)]
    session: Session,
}
