use snapfit::container;

pub struct Session;

pub struct Cart;

impl Cart {
    pub fn new(_session: Session) -> Self {
        Self
    }
}

pub struct Till;

impl Till {
    pub fn new(_session: Session, _cart: Cart) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    // Built in its own getter, and in the getters of the cart and the till,
    // twice in the till's.
    #[transient(async = true, build = factory)]
    session: Session,

    #[transient(deps = [session])]
    cart: Cart,

    #[transient(deps = [session, cart])]
    till: Till,
}
