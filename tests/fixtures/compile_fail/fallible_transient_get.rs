use std::sync::Arc;
use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

#[container]
pub struct Console {
    #[singleton(build = default)]
    vault: Arc<String>,
    #[transient(fallible = true)]
    session: Session,
}

pub fn session(console: &Console) -> Session {
    console.get_session()
}
