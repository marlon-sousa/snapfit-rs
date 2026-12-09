//! A sync container whose transients are built asynchronously: one awaited
//! itself, one made async by the transient it receives, one taking a borrowed
//! context, and one that can fail with a typed error, beside a sync singleton
//! that awaits a provider in its own method.

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use snapfit::container;

pub mod defaulted;

/// The singleton every session opens, which numbers each one.
#[derive(Default)]
pub struct Vault {
    opened: AtomicUsize,
    locked: AtomicBool,
}

impl Vault {
    pub fn lock(&self) {
        self.locked.store(true, Ordering::SeqCst);
    }

    async fn open(&self) -> usize {
        std::future::ready(self.opened.fetch_add(1, Ordering::SeqCst)).await
    }
}

pub struct Session {
    pub id: usize,
    pub vault: Arc<Vault>,
}

impl Session {
    pub async fn new(vault: Arc<Vault>) -> Self {
        let id = vault.open().await;
        Self { id, vault }
    }
}

/// Built at once from a session.
pub struct Transcript {
    pub session: Session,
}

impl Transcript {
    pub fn new(session: Session) -> Self {
        Self { session }
    }
}

/// Built once, at once, holding the provider of the async session.
pub struct Terminal {
    sessions: HarbourSessionProvider,
}

impl Terminal {
    pub fn new(sessions: HarbourSessionProvider) -> Self {
        Self { sessions }
    }

    pub async fn open(&self) -> Session {
        self.sessions.get().await
    }
}

/// The server a caller picks, which the login names.
pub struct ServerChoice {
    pub server: &'static str,
}

pub struct Login {
    pub server: &'static str,
}

/// Awaited, from a login built with the caller's context.
pub struct Connection {
    pub login: Login,
}

impl Connection {
    pub async fn new(login: Login) -> Self {
        std::future::ready(Self { login }).await
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Refused;

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the vault is locked")
    }
}

impl Error for Refused {}

pub struct Ticket {
    pub id: usize,
}

impl Ticket {
    pub async fn new(vault: Arc<Vault>) -> Result<Self, Refused> {
        if vault.locked.load(Ordering::SeqCst) {
            return Err(Refused);
        }
        Ok(Self {
            id: vault.open().await,
        })
    }
}

#[container]
pub struct Harbour {
    #[singleton(build = default)]
    vault: Arc<Vault>,
    #[transient(deps = [vault], async = true)]
    session: Session,
    #[transient(deps = [session])]
    transcript: Transcript,
    #[singleton(deps = [session])]
    terminal: Arc<Terminal>,
    #[transient(context = &ServerChoice, build = factory)]
    login: Login,
    #[transient(deps = [login], context = &ServerChoice, async = true)]
    connection: Connection,
    #[transient(deps = [vault], async = true, fallible = true, error = Refused)]
    ticket: Ticket,
}

impl HarbourFactories for Harbour {
    fn build_login(inputs: HarbourLoginInputs<'_>) -> Login {
        Login {
            server: inputs.context.server,
        }
    }
}
