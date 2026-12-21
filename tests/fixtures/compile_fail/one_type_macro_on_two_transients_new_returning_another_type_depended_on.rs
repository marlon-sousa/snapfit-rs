use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _t: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient]
    session: session_type!(),
    #[transient]
    spare: session_type!(),
    #[transient(deps = [session, spare])]
    cart: Cart,
    #[transient(deps = [session, spare])]
    till: Cart,
}
