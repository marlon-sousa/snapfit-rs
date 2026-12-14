use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Clock;
impl Clock { pub fn new() -> String { String::new() } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _c: Clock, _x: u8) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Clock, _k: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient]
    clock: Clock,
    #[transient(deps = [session, clock])]
    cart: Cart,
    #[transient(deps = [session, clock, cart])]
    till: Till,
}
