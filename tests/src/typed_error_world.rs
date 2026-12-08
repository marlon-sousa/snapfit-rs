//! What the scenarios about transients that name their errors built, kept apart from the rest of the world.

use snapfit::BuildError;

use crate::typed_error_containers::{
    RelaySessionError, Report, Terminal, TerminalArchiveError, TerminalReportError,
    TerminalSessionError, open_relay, open_terminal,
};

/// The error a getter returned, of the type that getter returns.
pub enum Failure {
    Session(TerminalSessionError),
    Report(TerminalReportError),
    Archive(TerminalArchiveError),
    Boxed(BuildError),
    Relayed(RelaySessionError),
}

#[derive(Default)]
pub struct TypedErrorRuns {
    terminal: Option<Terminal>,
    report: Option<Report>,
    failure: Option<Failure>,
}

impl TypedErrorRuns {
    pub fn open_terminal(&mut self) {
        self.terminal = Some(open_terminal());
    }

    pub fn terminal(&self) -> &Terminal {
        self.terminal
            .as_ref()
            .expect("the terminal must be built before When and Then steps")
    }

    /// Asks the container a macro declared for a session, on a server
    /// that refuses its password.
    pub fn ask_relayed_session(&mut self) {
        let relay = open_relay();
        relay.get_server().refuse_passwords();
        self.failure = relay.try_get_session().err().map(Failure::Relayed);
    }

    pub fn ask_session(&mut self) {
        self.failure = self
            .terminal()
            .try_get_session()
            .err()
            .map(Failure::Session);
    }

    /// Asks the session's provider, which builds it as its getter does.
    pub fn ask_session_from_provider(&mut self) {
        let provider = self.terminal().get_session_provider();
        self.failure = provider.get().err().map(Failure::Session);
    }

    pub fn ask_report(&mut self) {
        match self.terminal().try_get_report() {
            Ok(report) => self.report = Some(report),
            Err(error) => self.failure = Some(Failure::Report(error)),
        }
    }

    pub fn ask_archive(&mut self) {
        self.failure = self
            .terminal()
            .try_get_archive()
            .err()
            .map(Failure::Archive);
    }

    pub fn ask_dashboard(&mut self) {
        self.failure = self
            .terminal()
            .try_get_dashboard()
            .err()
            .map(Failure::Boxed);
    }

    /// Asks for an archive the way code that does not match on its error
    /// does: with `?`, into the function's `BuildError`.
    pub fn ask_archive_with_question_mark(&mut self) {
        fn archive(terminal: &Terminal) -> Result<(), BuildError> {
            terminal.try_get_archive()?;
            Ok(())
        }
        self.failure = archive(self.terminal()).err().map(Failure::Boxed);
    }

    pub fn report(&self) -> &Report {
        self.report
            .as_ref()
            .expect("the report must have been built before Then assertions")
    }

    pub fn failure(&self) -> &Failure {
        self.failure
            .as_ref()
            .expect("a getter must have failed before Then assertions")
    }

    pub fn take_failure(&mut self) -> Failure {
        self.failure
            .take()
            .expect("a getter must have failed before Then assertions")
    }
}
