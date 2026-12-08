use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

#[container]
pub struct Terminal {
    #[singleton(fallible = true, error = std::io::Error)]
    session: std::sync::Arc<Session>,
}
