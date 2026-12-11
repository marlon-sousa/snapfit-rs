use snapfit::container;
pub struct Wrapper<T>(pub T);
pub struct Session;
impl Wrapper<Session> { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Wrapper<Session>) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Wrapper<Session>, _c: Cart) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient]
    session: Wrapper<session_type!()>,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
