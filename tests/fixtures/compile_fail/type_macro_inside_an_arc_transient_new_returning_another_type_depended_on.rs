use std::sync::Arc;
use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Arc<Session>) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient]
    session: Arc<session_type!()>,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Cart,
}
