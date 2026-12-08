use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

#[container]
pub struct Terminal {
    #[transient(fallible = true, error = std::io::Error, error = std::io::Error)]
    session: Session,
}
