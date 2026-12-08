use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Self {
        Self
    }
}

#[container]
pub struct Terminal {
    #[transient(error = std::io::Error)]
    session: Session,
}
