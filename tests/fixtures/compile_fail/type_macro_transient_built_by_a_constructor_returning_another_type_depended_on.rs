use snapfit::container;
pub struct Session;
impl Session { pub fn make() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient(build = constructor(make))]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Cart,
}
