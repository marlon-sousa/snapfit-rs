use std::sync::Arc;
use snapfit::container;

pub struct Server;

impl Server {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

#[container]
pub struct Terminal {
    #[singleton(fallible = true, error = std::io::Error)]
    server: Arc<Server>,

    #[transient(error = std::io::Error)]
    session: Session,

    #[transient(fallible = true, error = std::io::Error, build = constructor(new))]
    self_: Session,
}
