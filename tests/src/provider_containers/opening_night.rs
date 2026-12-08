//! Two theatres whose door check, a fallible singleton, asks the provider of
//! a ticket that can fail for one ticket while the container is built: one
//! with tickets left, which opens, and one sold out, whose `try_new()` fails.

use std::sync::Arc;

use snapfit::{BuildError, container};

use super::box_office::{Stock, Ticket};

pub struct OpeningNightDoorCheck;

impl OpeningNightDoorCheck {
    pub fn new(tickets: OpeningNightTicketProvider) -> Result<Self, BuildError> {
        tickets.get()?;
        Ok(Self)
    }
}

#[container]
pub struct OpeningNight {
    #[singleton(build = default)]
    stock: Arc<Stock>,

    #[transient(deps = [stock], fallible = true, build = constructor(issue))]
    ticket: Ticket,

    #[singleton(deps = [ticket], fallible = true)]
    door_check: Arc<OpeningNightDoorCheck>,
}

pub struct SoldOutNightDoorCheck;

impl SoldOutNightDoorCheck {
    pub fn new(tickets: SoldOutNightTicketProvider) -> Result<Self, BuildError> {
        tickets.get()?;
        Ok(Self)
    }
}

#[container]
pub struct SoldOutNight {
    #[singleton(build = constructor(sold_out))]
    stock: Arc<Stock>,

    #[transient(deps = [stock], fallible = true, build = constructor(issue))]
    ticket: Ticket,

    #[singleton(deps = [ticket], fallible = true)]
    door_check: Arc<SoldOutNightDoorCheck>,
}
