use snapfit::container;

pub struct Session;

pub struct Cart;

impl Cart {
    pub fn new(_session: Session) -> Self {
        Self
    }
}

pub struct Receipt;

#[container]
pub struct Shop {
    #[transient(build = factory)]
    session: Session,

    #[transient(deps = [session])]
    cart: Cart,

    #[transient(deps = [session, cart], build = factory)]
    receipt: Receipt,
}
