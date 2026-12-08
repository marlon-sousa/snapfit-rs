//! A box office whose ticket can fail to be issued, handed to its counter as
//! a provider whose `get` returns the ticket's `Result`, and fields named
//! like provider getters whose own getters can fail.

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use snapfit::{BuildError, container};

#[derive(Debug)]
pub struct SoldOut;

impl fmt::Display for SoldOut {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the show is sold out")
    }
}

impl Error for SoldOut {}

#[derive(Default)]
pub struct Stock {
    sold_out: AtomicBool,
}

impl Stock {
    /// Stock for a show that sold out before the theatre opened.
    pub fn sold_out() -> Self {
        Self {
            sold_out: AtomicBool::new(true),
        }
    }

    pub fn sell_out(&self) {
        self.sold_out.store(true, Ordering::SeqCst);
    }
}

pub struct Ticket;

impl Ticket {
    pub fn issue(stock: Arc<Stock>) -> Result<Self, SoldOut> {
        if stock.sold_out.load(Ordering::SeqCst) {
            Err(SoldOut)
        } else {
            Ok(Self)
        }
    }
}

/// A receipt for a ticket, which can fail only because the ticket can.
pub struct Receipt;

impl Receipt {
    pub fn new(_ticket: Ticket) -> Self {
        Self
    }
}

/// A wristband whose issue can fail itself.
pub struct Wristband;

impl Wristband {
    pub fn issue(stock: Arc<Stock>) -> Result<Self, SoldOut> {
        Ticket::issue(stock).map(|_| Self)
    }
}

pub struct Pass;

impl Pass {
    pub fn new() -> Self {
        Self
    }
}

pub struct TicketCounter {
    tickets: BoxOfficeTicketProvider,
}

impl TicketCounter {
    pub fn new(tickets: BoxOfficeTicketProvider) -> Self {
        Self { tickets }
    }

    pub fn sell(&self) -> Result<Ticket, BuildError> {
        self.tickets.get()
    }
}

#[container]
pub struct BoxOffice {
    #[singleton(build = default)]
    stock: Arc<Stock>,

    #[transient(deps = [stock], fallible = true, build = constructor(issue))]
    ticket: Ticket,

    #[singleton(deps = [ticket])]
    counter: Arc<TicketCounter>,

    /// Named like the ticket's provider getter, but its getter is
    /// try_get_ticket_provider, since its ticket can fail.
    #[transient(deps = [ticket])]
    ticket_provider: Receipt,

    #[transient]
    pass: Pass,

    /// Named like the pass's provider getter, but its getter is
    /// try_get_pass_provider, since it can fail itself.
    #[transient(deps = [stock], fallible = true, build = constructor(issue))]
    pass_provider: Wristband,
}
