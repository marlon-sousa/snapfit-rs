use std::sync::Arc;
use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

#[container(field_defaults(leaf_build = default))]
pub struct Console {
    #[transient(fallible = true)]
    session: Session,
    #[singleton]
    vault: Arc<String>,
}
