//! Ticket counters whose transient tickets are each made another way: by a
//! named constructor, a builder, `Default` or the container's `leaf_build`,
//! and a receipt that takes a ticket of its own.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use snapfit::container;

static NEXT_TICKET: AtomicU32 = AtomicU32::new(1);

fn next_number() -> u32 {
    NEXT_TICKET.fetch_add(1, Ordering::Relaxed)
}

#[derive(Default)]
pub struct Counter;

/// A numbered ticket, which says how it was made.
pub struct Ticket {
    pub number: u32,
    pub made_by: &'static str,
}

impl Ticket {
    pub fn issue(_counter: Arc<Counter>) -> Self {
        Self {
            number: next_number(),
            made_by: "constructor",
        }
    }
}

#[bon::bon]
impl Ticket {
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn print(counter: Arc<Counter>) -> Self {
        let _ = counter;
        Self {
            number: next_number(),
            made_by: "builder",
        }
    }
}

impl Default for Ticket {
    fn default() -> Self {
        Self {
            number: next_number(),
            made_by: "default",
        }
    }
}

pub struct Receipt {
    pub ticket: Ticket,
}

impl Receipt {
    pub fn new(ticket: Ticket) -> Self {
        Self { ticket }
    }
}

#[container]
pub struct TicketDesk {
    #[singleton(build = default)]
    counter: Arc<Counter>,

    #[transient(deps = [counter], build = constructor(issue))]
    issued: Ticket,

    #[transient(deps = [counter], build = builder)]
    printed: Ticket,

    #[transient(build = default)]
    blank: Ticket,

    #[transient(deps = [issued])]
    receipt: Receipt,
}

#[container(leaf_build = default)]
pub struct LeafDesk {
    #[transient]
    leaf: Ticket,
}
