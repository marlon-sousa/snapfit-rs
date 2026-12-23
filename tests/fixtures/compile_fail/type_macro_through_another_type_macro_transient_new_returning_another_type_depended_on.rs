use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
macro_rules! inner { () => { Session }; }
macro_rules! outer { () => { inner!() }; }
#[container]
pub struct Shop {
    #[transient]
    session: outer!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
