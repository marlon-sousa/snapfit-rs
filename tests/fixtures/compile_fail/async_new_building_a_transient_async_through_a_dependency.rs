use snapfit::container;

pub struct Session;
impl Session {
    pub async fn new() -> Self { Self }
}
pub struct Cart;
impl Cart {
    pub async fn new(_s: Session) -> Self { Self }
}

#[container]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
