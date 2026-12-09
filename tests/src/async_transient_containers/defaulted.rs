//! A sync container whose fields are async by default: a transient that
//! follows the default, one that says `async = false`, and one that says
//! `async = false` but receives a fresh value of the first.

use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Quay;

pub struct Berth {
    pub quay: Arc<Quay>,
}

impl Berth {
    pub async fn new(quay: Arc<Quay>) -> Self {
        std::future::ready(Self { quay }).await
    }
}

#[derive(Default)]
pub struct Note;

pub struct Log {
    pub berth: Berth,
}

impl Log {
    pub fn new(berth: Berth) -> Self {
        Self { berth }
    }
}

#[container(field_defaults(async = true))]
pub struct Dock {
    #[singleton(build = default, async = false)]
    quay: Arc<Quay>,
    #[transient(deps = [quay])]
    berth: Berth,
    #[transient(build = default, async = false)]
    note: Note,
    #[transient(deps = [berth], async = false)]
    log: Log,
}
