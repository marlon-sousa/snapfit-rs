use std::sync::Arc;
use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Arc<Session>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Arc<Session>, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: Arc<Session>,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
