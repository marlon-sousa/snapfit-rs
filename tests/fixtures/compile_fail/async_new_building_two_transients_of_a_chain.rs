use snapfit::container;
pub struct Session;
impl Session { pub async fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub async fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [cart])]
    till: Till,
}
