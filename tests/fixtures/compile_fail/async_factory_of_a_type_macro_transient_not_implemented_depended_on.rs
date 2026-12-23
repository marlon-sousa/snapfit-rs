use snapfit::container;

pub struct Session;

macro_rules! session_type {
    () => {
        Session
    };
}

pub struct Cart;

impl Cart {
    pub fn new(_session: Session) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(deps = [session])]
    cart: Cart,

    #[transient(async = true, build = factory)]
    session: session_type!(),
}
