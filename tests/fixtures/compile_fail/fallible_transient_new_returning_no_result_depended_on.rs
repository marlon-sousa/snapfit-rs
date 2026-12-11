use snapfit::container;

pub struct Session;
impl Session {
    pub fn new() -> Self {
        Self
    }
}
pub struct Cart;
impl Cart {
    pub fn new(_s: Session) -> Self {
        Self
    }
}
pub struct Till;
impl Till {
    pub fn new(_s: Session, _c: Cart) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(fallible = true)]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
