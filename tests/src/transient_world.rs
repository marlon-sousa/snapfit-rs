//! The containers the scenarios about transients open, and the fields they
//! name, kept apart from the rest of the world.

use cucumber::Parameter;
use strum::EnumString;

use crate::transient_containers::shop::{CartShop, SessionShop};
use crate::transient_containers::tellers::{Bank, Teller, TellerKind};
use crate::transient_containers::through_macros::Kiosk;
use crate::transient_containers::tickets::{LeafDesk, Ticket, TicketDesk};

/// A transient ticket field of the ticket desks, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "ticket_field", regex = "issued|printed|blank|leaf")]
pub enum TicketField {
    Issued,
    Printed,
    Blank,
    Leaf,
}

/// A transient teller field of the bank, as a scenario names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[strum(serialize_all = "lowercase")]
#[param(name = "teller_field", regex = "clerk|machine|dynamic")]
pub enum TellerField {
    Clerk,
    Machine,
    Dynamic,
}

/// The number and kind of the teller one get returned.
pub type Served = (u32, TellerKind);

impl TellerField {
    fn serve(self, bank: &Bank) -> Served {
        match self {
            Self::Clerk => served(&bank.get_clerk()),
            Self::Machine => served(&*bank.get_machine()),
            Self::Dynamic => served(&*bank.get_dynamic()),
        }
    }
}

fn served(teller: &(impl Teller + ?Sized)) -> Served {
    (teller.number(), teller.kind())
}

#[derive(Default)]
pub struct TransientRuns {
    cart_shop: Option<CartShop>,
    session_shop: Option<SessionShop>,
    ticket_desks: Option<(TicketDesk, LeafDesk)>,
    bank: Option<Bank>,
    kiosk: Option<Kiosk>,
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
        self.ticket_desks = Some((TicketDesk::new(), LeafDesk::new()));
    }

    fn ticket_desks(&self) -> &(TicketDesk, LeafDesk) {
        self.ticket_desks
            .as_ref()
            .expect("the ticket desks must be opened before Then assertions")
    }

    pub fn ticket_desk(&self) -> &TicketDesk {
        &self.ticket_desks().0
    }

    /// A ticket from the getter of the field a scenario names.
    pub fn ticket(&self, field: TicketField) -> Ticket {
        let (desk, leaf) = self.ticket_desks();
        match field {
            TicketField::Issued => desk.get_issued(),
            TicketField::Printed => desk.get_printed(),
            TicketField::Blank => desk.get_blank(),
            TicketField::Leaf => leaf.get_leaf(),
        }
    }

    pub fn open_bank(&mut self) {
        self.bank = Some(Bank::new());
    }

    /// What a get of the teller field a scenario names served.
    pub fn serve(&self, field: TellerField) -> Served {
        field.serve(
            self.bank
                .as_ref()
                .expect("the bank must be opened before Then assertions"),
        )
    }

    pub fn open_kiosk(&mut self) {
        self.kiosk = Some(Kiosk::new());
    }

    pub fn kiosk(&self) -> &Kiosk {
        self.kiosk
            .as_ref()
            .expect("the kiosk must be opened before Then assertions")
    }
}
