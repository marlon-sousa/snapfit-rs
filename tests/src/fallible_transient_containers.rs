//! A container whose transients can fail: one by its own constructor, two
//! because a fresh value they need can fail, and one built by a factory that
//! can fail too.

use std::error::Error;
use std::fmt;
use std::sync::{Arc, Mutex};

use snapfit::container;

#[derive(Debug, PartialEq, Eq)]
pub struct VaultLocked;

impl fmt::Display for VaultLocked {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the vault is locked")
    }
}

impl Error for VaultLocked {}

#[derive(Debug, PartialEq, Eq)]
pub struct ArchiveFull;

impl fmt::Display for ArchiveFull {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the archive is full")
    }
}

impl Error for ArchiveFull {}

/// The singleton every session opens, which the scenarios lock or fill, and
/// which records what was built from it.
#[derive(Default)]
pub struct Vault {
    locked: Mutex<bool>,
    archive_full: Mutex<bool>,
    events: Mutex<Vec<&'static str>>,
}

impl Vault {
    pub fn lock(&self) {
        *self
            .locked
            .lock()
            .expect("the vault's lock is never poisoned") = true;
    }

    pub fn fill_archive(&self) {
        *self
            .archive_full
            .lock()
            .expect("the archive's flag is never poisoned") = true;
    }

    pub fn events(&self) -> Vec<&'static str> {
        self.events
            .lock()
            .expect("the vault's events are never poisoned")
            .clone()
    }

    fn record(&self, event: &'static str) {
        self.events
            .lock()
            .expect("the vault's events are never poisoned")
            .push(event);
    }

    fn is_locked(&self) -> bool {
        *self
            .locked
            .lock()
            .expect("the vault's lock is never poisoned")
    }

    fn is_archive_full(&self) -> bool {
        *self
            .archive_full
            .lock()
            .expect("the archive's flag is never poisoned")
    }
}

pub struct Session {
    pub vault: Arc<Vault>,
}

impl Session {
    pub fn new(vault: Arc<Vault>) -> Result<Self, VaultLocked> {
        if vault.is_locked() {
            return Err(VaultLocked);
        }
        vault.record("session opened");
        Ok(Self { vault })
    }
}

pub struct Report {
    pub session: Session,
}

impl Report {
    pub fn new(session: Session) -> Self {
        session.vault.record("report built");
        Self { session }
    }
}

pub struct Summary {
    pub report: Report,
}

impl Summary {
    pub fn new(report: Report) -> Self {
        report.session.vault.record("summary built");
        Self { report }
    }
}

pub struct Transcript {
    pub session: Session,
}

#[container]
pub struct Console {
    #[singleton(build = default)]
    vault: Arc<Vault>,

    #[transient(deps = [vault], fallible = true)]
    session: Session,

    #[transient(deps = [session])]
    report: Report,

    #[transient(deps = [report])]
    summary: Summary,

    #[transient(deps = [session], fallible = true, build = factory)]
    transcript: Transcript,
}

impl ConsoleFactories for Console {
    fn build_transcript(
        inputs: ConsoleTranscriptInputs,
    ) -> Result<Transcript, Box<dyn Error + Send + Sync>> {
        let vault = Arc::clone(&inputs.session.vault);
        vault.record("transcript factory called");
        if vault.is_archive_full() {
            return Err(Box::new(ArchiveFull));
        }
        Ok(Transcript {
            session: inputs.session,
        })
    }
}

/// Built by `new`, as every container whose singletons cannot fail is,
/// however many of its transients can.
pub fn open_console() -> Console {
    <Console as snapfit::Container>::new()
}
