use snapfit::container;
#[derive(Debug)] pub struct E;
impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("e") } }
impl std::error::Error for E {}
pub struct Session;
impl Session { pub fn new() -> Result<u32, E> { Ok(1) } }
macro_rules! session_type { () => { Session }; }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(fallible = true, error = E)]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Cart,
}
