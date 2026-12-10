use snapfit::container;

pub struct Session;
impl Session {
    pub fn new() -> Self {
        Self
    }
}
pub struct Cart;
impl Cart {
    pub fn new(_s: u32) -> Self {
        Self
    }
}
pub struct Till;
impl Till {
    pub fn new(_c: Cart) -> Self {
        Self
    }
}
pub struct Receipt;
impl Receipt {
    pub fn new(_c: Cart) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [cart])]
    till: Till,
    #[transient(deps = [cart])]
    receipt: Receipt,
}
