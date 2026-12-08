//! A public library whose crate warns on every public item without a doc,
//! holding transients that name their errors, through a constructor, a
//! factory and a context, a transient that cannot fail built from them, and
//! one whose chain holds a field naming no error, and one naming an error
//! type private to the crate, none of whose generated items may be reported.
#![warn(missing_docs)]

use std::fmt;
use std::sync::Arc;
use snapfit::container;

/// Why a session did not open.
#[derive(Debug)]
pub struct OpenFailed;

impl fmt::Display for OpenFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the session did not open")
    }
}

impl std::error::Error for OpenFailed {}

/// Why the drawer stayed shut, an error private to this crate.
#[derive(Debug)]
struct Jammed;

impl fmt::Display for Jammed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the drawer is jammed")
    }
}

impl std::error::Error for Jammed {}

/// A cash drawer, whose error is private to this crate.
pub struct Drawer;

impl Drawer {
    fn open() -> Result<Self, Jammed> {
        Ok(Self)
    }
}

/// The server sessions open.
#[derive(Default)]
pub struct Server;

/// A session, which can fail to open.
pub struct Session;

impl Session {
    /// Opens a session on `server`.
    pub fn open(_server: Arc<Server>) -> Result<Self, OpenFailed> {
        Ok(Self)
    }
}

/// A report of a session, which cannot fail itself.
pub struct Report;

impl Report {
    /// A report of `session`.
    pub fn new(_session: Session) -> Self {
        Self
    }
}

/// The request an archive is made for.
pub struct Request;

/// An archive, made by a factory for a request.
pub struct Archive;

/// A monitor, whose error is a `String`.
pub struct Monitor;

impl Monitor {
    /// A monitor, or the words of why it is offline.
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }
}

/// A dashboard of a session and a monitor.
pub struct Dashboard;

impl Dashboard {
    /// A dashboard of `session` and `monitor`.
    pub fn new(_session: Session, _monitor: Monitor) -> Self {
        Self
    }
}

/// The terminal whose transients name their errors.
#[container]
pub struct Terminal {
    #[singleton(build = default)]
    server: Arc<Server>,

    #[transient(deps = [server], fallible = true, error = OpenFailed, build = constructor(open))]
    session: Session,

    #[transient(deps = [session])]
    report: Report,

    #[transient(deps = [session], context = &Request, fallible = true, error = std::io::Error, build = factory)]
    archive: Archive,

    #[transient(fallible = true)]
    monitor: Monitor,

    #[transient(deps = [session, monitor])]
    dashboard: Dashboard,

    #[transient(fallible = true, error = Jammed, build = constructor(open))]
    drawer: Drawer,
}

impl TerminalFactories for Terminal {
    fn build_archive(_inputs: TerminalArchiveInputs<'_>) -> Result<Archive, std::io::Error> {
        Ok(Archive)
    }
}
