#![deny(deprecated)]
use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[deprecated]
#[container]
pub struct Shop {
    #[transient]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
}
