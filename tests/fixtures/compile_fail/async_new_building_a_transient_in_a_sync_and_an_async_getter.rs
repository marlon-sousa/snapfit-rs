use snapfit::container;
pub struct Session;
impl Session { pub async fn new() -> Self { Self } }
pub struct Clock;
impl Clock { pub async fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _c: Clock) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [session, clock])]
    cart: Cart,
}
