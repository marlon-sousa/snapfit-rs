//! A container whose transients name the errors they fail with, so that
//! their getters return an enum of the fields that can fail, and one whose
//! chain holds a field naming none, whose getter returns `BuildError`.

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use snapfit::container;

/// Why a session did not open, in words a caller shows as they are.
#[derive(Debug, PartialEq, Eq)]
pub struct OpenFailed {
    pub sentence: &'static str,
}

impl fmt::Display for OpenFailed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.sentence)
    }
}

impl Error for OpenFailed {}

#[derive(Debug, PartialEq, Eq)]
pub struct ArchiveFull;

impl fmt::Display for ArchiveFull {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the archive is full")
    }
}

impl Error for ArchiveFull {}

/// The singleton every session opens, which the scenarios lock or fill.
#[derive(Default)]
pub struct Server {
    refusing: AtomicBool,
    archive_full: AtomicBool,
    offline: AtomicBool,
}

impl Server {
    pub fn refuse_passwords(&self) {
        self.refusing.store(true, Ordering::SeqCst);
    }

    pub fn fill_archive(&self) {
        self.archive_full.store(true, Ordering::SeqCst);
    }

    pub fn go_offline(&self) {
        self.offline.store(true, Ordering::SeqCst);
    }
}

pub struct Session {
    pub server: Arc<Server>,
}

impl Session {
    pub fn open(server: Arc<Server>) -> Result<Self, OpenFailed> {
        if server.refusing.load(Ordering::SeqCst) {
            return Err(OpenFailed {
                sentence: "The server refused the password",
            });
        }
        Ok(Self { server })
    }
}

pub struct Report {
    pub session: Session,
}

impl Report {
    pub fn new(session: Session) -> Self {
        Self { session }
    }
}

/// Archived from a session, whose server may have no room left.
pub struct Archive;

/// Fails with a `String`, so its field names no error type.
pub struct Monitor;

impl Monitor {
    pub fn new(server: Arc<Server>) -> Result<Self, String> {
        match server.offline.load(Ordering::SeqCst) {
            true => Err("the monitor is offline".to_string()),
            false => Ok(Self),
        }
    }
}

pub struct Dashboard;

impl Dashboard {
    pub fn new(_session: Session, _monitor: Monitor) -> Self {
        Self
    }
}

#[container]
pub struct Terminal {
    #[singleton(build = default)]
    server: Arc<Server>,

    #[transient(deps = [server], fallible = true, error = OpenFailed, build = constructor(open))]
    session: Session,

    #[transient(deps = [session])]
    report: Report,

    #[transient(deps = [session], fallible = true, error = ArchiveFull, build = factory)]
    archive: Archive,

    #[transient(deps = [server], fallible = true)]
    monitor: Monitor,

    #[transient(deps = [session, monitor])]
    dashboard: Dashboard,
}

impl TerminalFactories for Terminal {
    fn build_archive(inputs: TerminalArchiveInputs) -> Result<Archive, ArchiveFull> {
        if inputs.session.server.archive_full.load(Ordering::SeqCst) {
            return Err(ArchiveFull);
        }
        Ok(Archive)
    }
}

/// Built by `new`: no singleton of it can fail.
pub fn open_terminal() -> Terminal {
    <Terminal as snapfit::Container>::new()
}

/// Declares a container whose session's error type the macro passes on as
/// loose tokens, so that the generated code reads it with their hygiene.
macro_rules! relay {
    ($($error:tt)*) => {
        #[container]
        pub struct Relay {
            #[singleton(build = default)]
            server: Arc<Server>,

            #[transient(deps = [server], fallible = true, error = $($error)*, build = constructor(open))]
            session: Session,
        }
    };
}

relay!(OpenFailed);

/// Built by `new`, as `Terminal` is.
pub fn open_relay() -> Relay {
    <Relay as snapfit::Container>::new()
}
