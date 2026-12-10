use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Self {
        Self
    }
}

#[container(field_defaults(fallible = true))]
pub struct Terminal {
    #[transient(fallible = false, error = std::io::Error)]
    session: Session,
}

#[container(field_defaults(fallible = false))]
pub struct Kiosk {
    #[transient(error = std::io::Error)]
    session: Session,
}
