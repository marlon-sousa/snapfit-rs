//! The containers the scenarios about transients open, kept apart from the
//! rest of the world.

use crate::transient_containers::shop::{CartShop, SessionShop};
use crate::transient_containers::tellers::Bank;
use crate::transient_containers::tickets::{LeafDesk, Ticket, TicketDesk};

#[derive(Default)]
pub struct TransientRuns {
    cart_shop: Option<CartShop>,
    session_shop: Option<SessionShop>,
    ticket_desk: Option<TicketDesk>,
    leaf_desk: Option<LeafDesk>,
    bank: Option<Bank>,
}

impl TransientRuns {
    pub fn open_cart_shop(&mut self) {
        self.cart_shop = Some(CartShop::new());
    }

    pub fn cart_shop(&self) -> &CartShop {
        self.cart_shop
            .as_ref()
            .expect("the cart shop must be opened before Then assertions")
    }

    pub fn open_session_shop(&mut self) {
        self.session_shop = Some(SessionShop::new());
    }

    pub fn session_shop(&self) -> &SessionShop {
        self.session_shop
            .as_ref()
            .expect("the session shop must be opened before Then assertions")
    }

    pub fn open_ticket_desks(&mut self) {
        self.ticket_desk = Some(TicketDesk::new());
        self.leaf_desk = Some(LeafDesk::new());
    }

    pub fn ticket_desk(&self) -> &TicketDesk {
        self.ticket_desk
            .as_ref()
            .expect("the ticket desks must be opened before Then assertions")
    }

    /// Two tickets from the getter of the field a scenario names.
    pub fn two_tickets(&self, field: &str) -> [Ticket; 2] {
        let desk = self.ticket_desk();
        let leaf = self
            .leaf_desk
            .as_ref()
            .expect("the ticket desks must be opened before Then assertions");
        [(); 2].map(|()| match field {
            "issued" => desk.get_issued(),
            "printed" => desk.get_printed(),
            "blank" => desk.get_blank(),
            "leaf" => leaf.get_leaf(),
            other => panic!("no ticket desk has a ticket field named {other}"),
        })
    }

    pub fn open_bank(&mut self) {
        self.bank = Some(Bank::new());
    }

    pub fn bank(&self) -> &Bank {
        self.bank
            .as_ref()
            .expect("the bank must be opened before Then assertions")
    }
}
