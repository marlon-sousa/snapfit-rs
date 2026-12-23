use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
macro_rules! shop {
    ($session:ty) => {
        #[container]
        pub struct Shop {
            #[transient]
            session: $session,
            #[transient(deps = [session])]
            cart: Cart,
            #[transient(deps = [session, cart])]
            till: Till,
        }
    };
}
shop!(session_type!());
