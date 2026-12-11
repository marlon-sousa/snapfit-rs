use snapfit::container;

pub struct Session;
impl Session {
    pub fn new() -> u32 {
        1
    }
}
pub struct Cart;
impl Cart {
    pub fn new(_s: Session) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
pub struct Till;
impl Till {
    pub fn new(_s: Session, _c: Cart) -> Self {
        Self
    }
}
