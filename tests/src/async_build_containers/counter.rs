//! A transient built afresh by an async factory on every get, in a
//! container that stays sync.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

#[derive(Default)]
pub struct TicketRoll {
    issued: AtomicU32,
}

impl TicketRoll {
    async fn next(&self) -> u32 {
        self.issued.fetch_add(1, Ordering::SeqCst) + 1
    }
}

pub struct Ticket {
    pub number: u32,
}

#[container]
pub struct Counter {
    #[singleton(build = default)]
    roll: Arc<TicketRoll>,

    #[transient(deps = [roll], async = true, build = factory)]
    ticket: Ticket,
}

impl CounterFactories for Counter {
    async fn build_ticket(inputs: CounterTicketInputs) -> Ticket {
        Ticket {
            number: inputs.roll.next().await,
        }
    }
}
