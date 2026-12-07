use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Session;

#[container]
pub struct Console {
    #[transient(fallible = true, build = default)]
    session: Session,
    #[singleton(build = default)]
    vault: Arc<String>,
}
