use snapfit::container;
pub struct Wrapper<T>(pub T);
pub struct Session;
impl Wrapper<Session> { pub async fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Wrapper<Session>) -> Self { Self } }
pub struct Till;
impl Till { pub async fn new(_s: Wrapper<Session>, _c: Cart) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient(async = true)]
    session: Wrapper<session_type!()>,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(async = true, deps = [session, cart])]
    till: Till,
}
