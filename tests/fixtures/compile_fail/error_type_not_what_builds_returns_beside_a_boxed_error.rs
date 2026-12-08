use snapfit::container;

#[derive(Debug)]
pub struct OpenFailed;

impl std::fmt::Display for OpenFailed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the session did not open")
    }
}

impl std::error::Error for OpenFailed {}

pub struct Server;

impl Server {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

pub struct Session;

impl Session {
    pub fn new(_server: Server) -> Result<Self, std::io::Error> {
        Ok(Self)
    }
}

#[container]
pub struct Terminal {
    #[transient(fallible = true)]
    server: Server,

    #[transient(deps = [server], fallible = true, error = OpenFailed)]
    session: Session,
}
