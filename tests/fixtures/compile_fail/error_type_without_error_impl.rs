use snapfit::container;

/// Not an `Error`: it implements neither `Debug` nor `Display`.
pub struct Plain;

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, Plain> {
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
    #[transient(fallible = true, error = Plain)]
    session: Session,

    #[transient(deps = [session])]
    report: Report,
}
