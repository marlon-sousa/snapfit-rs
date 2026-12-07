use snapfit::container;

#[derive(Debug)]
pub struct OpenFailed;

impl std::fmt::Display for OpenFailed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the session did not open")
    }
}

impl std::error::Error for OpenFailed {}

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, std::io::Error> {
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
    #[transient(fallible = true, error = OpenFailed)]
    session: Session,

    #[transient(deps = [session])]
    report: Report,
}
