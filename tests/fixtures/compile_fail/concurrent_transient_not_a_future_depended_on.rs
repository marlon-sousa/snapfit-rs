use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub async fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[transient(deps = [session], async = true)]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
