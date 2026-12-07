//! What the scenarios about transients that can fail built, kept apart from the rest of the world.

use snapfit::BuildError;

use crate::fallible_transient_containers::{Console, Session, Summary, Transcript, open_console};

#[derive(Default)]
pub struct TransientFailures {
    console: Option<Console>,
    sessions: Vec<Session>,
    summary: Option<Summary>,
    transcript: Option<Transcript>,
    failure: Option<BuildError>,
}

impl TransientFailures {
    pub fn open_console(&mut self) {
        self.console = Some(open_console());
    }

    pub fn console(&self) -> &Console {
        self.console
            .as_ref()
            .expect("the console must be built before When and Then steps")
    }

    pub fn ask_sessions(&mut self, count: usize) {
        let console = self.console();
        let sessions = (0..count)
            .map(|_| console.try_get_session())
            .collect::<Result<Vec<_>, _>>()
            .expect("every session opens while the vault is open");
        self.sessions = sessions;
    }

    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    pub fn ask_session(&mut self) {
        self.failure = self.console().try_get_session().err();
    }

    pub fn ask_summary(&mut self) {
        match self.console().try_get_summary() {
            Ok(summary) => self.summary = Some(summary),
            Err(error) => self.failure = Some(error),
        }
    }

    pub fn summary(&self) -> &Summary {
        self.summary
            .as_ref()
            .expect("the summary must have been built before Then assertions")
    }

    pub fn ask_transcript(&mut self) {
        match self.console().try_get_transcript() {
            Ok(transcript) => self.transcript = Some(transcript),
            Err(error) => self.failure = Some(error),
        }
    }

    pub fn failure(&self) -> &BuildError {
        self.failure
            .as_ref()
            .expect("a getter must have failed before Then assertions")
    }

    pub fn take_failure(&mut self) -> BuildError {
        self.failure
            .take()
            .expect("a getter must have failed before Then assertions")
    }

    pub fn put_back(&mut self, failure: BuildError) {
        self.failure = Some(failure);
    }

    pub fn transcript(&self) -> Option<&Transcript> {
        self.transcript.as_ref()
    }
}
