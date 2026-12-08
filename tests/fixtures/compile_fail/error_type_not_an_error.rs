use snapfit::container;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

pub struct Report;

impl Report {
    pub fn new(_session: Session) -> Self {
        Self
    }
}

#[container]
pub struct Terminal {
    #[transient(fallible = true, error = String)]
    session: Session,

    #[transient(deps = [session])]
    report: Report,
}
