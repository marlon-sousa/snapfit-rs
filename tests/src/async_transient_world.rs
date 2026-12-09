//! The container the scenarios about async transients open, kept apart from
//! the rest of the world.

use std::sync::Arc;

use crate::async_transient_containers::{Harbour, Session};
use crate::tasks::spawn;

/// What one session read: its id, and whether it holds the container's vault.
pub struct SessionRead {
    pub id: usize,
    pub shares_vault: bool,
}

#[derive(Default)]
pub struct AsyncTransientRuns {
    harbour: Option<Harbour>,
}

impl AsyncTransientRuns {
    /// Opens the harbour with its synchronous `new()`, which awaits nothing.
    pub fn open_harbour(&mut self) {
        self.harbour = Some(<Harbour as snapfit::Container>::new());
    }

    pub fn harbour(&self) -> &Harbour {
        self.harbour
            .as_ref()
            .expect("the harbour must be opened before Then assertions")
    }

    pub fn read(&self, session: &Session) -> SessionRead {
        SessionRead {
            id: session.id,
            shares_vault: Arc::ptr_eq(&session.vault, &self.harbour().get_vault()),
        }
    }

    /// A session made by a clone of the provider awaited in a task on
    /// another thread, and one made after it by the provider kept here.
    pub async fn sessions_from_a_task(&self) -> [SessionRead; 2] {
        let provider = self.harbour().get_session_provider();
        let moved = provider.clone();
        let there = spawn(async move { moved.get().await })
            .join()
            .expect("the task making a session must not panic");
        let here = provider.get().await;
        [there, here].map(|session| self.read(&session))
    }
}
