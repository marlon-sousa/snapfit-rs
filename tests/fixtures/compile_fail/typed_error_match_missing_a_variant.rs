use snapfit::container;

#[derive(Debug)]
pub struct OpenFailed;

impl std::fmt::Display for OpenFailed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the session did not open")
    }
}

impl std::error::Error for OpenFailed {}

#[derive(Debug)]
pub struct ArchiveFull;

impl std::fmt::Display for ArchiveFull {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the archive is full")
    }
}

impl std::error::Error for ArchiveFull {}

pub struct Session;

impl Session {
    pub fn new() -> Result<Self, OpenFailed> {
        Ok(Self)
    }
}

pub struct Archive;

impl Archive {
    pub fn new(_session: Session) -> Result<Self, ArchiveFull> {
        Ok(Self)
    }
}

#[container]
pub struct Terminal {
    #[transient(fallible = true, error = OpenFailed)]
    session: Session,

    // A dependency that can fail, added after the match below was written.
    #[transient(deps = [session], fallible = true, error = ArchiveFull)]
    archive: Archive,
}

pub fn words(terminal: &Terminal) -> &'static str {
    match terminal.try_get_archive() {
        Ok(_) => "archived",
        Err(TerminalArchiveError::Archive(_)) => "the archive is full",
    }
}
