use snapfit::container;
pub struct Session;
impl Session { pub async fn new() -> u32 { 1 } }
pub struct Clock;
impl Clock { pub async fn new() -> String { String::new() } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _c: Clock, _x: u8) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Clock, _k: Cart) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [session, clock])]
    cart: Cart,
    #[transient(deps = [session, clock, cart])]
    till: Till,
}
