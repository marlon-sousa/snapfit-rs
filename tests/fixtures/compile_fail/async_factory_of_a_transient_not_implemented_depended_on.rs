use snapfit::container;

pub struct Session;

pub struct Cart;

impl Cart {
    pub fn new(_session: Session) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(async = true, build = factory)]
    session: Session,

    #[transient(deps = [session])]
    cart: Cart,
}
