use snapfit::container;
pub struct Session;
pub struct SessionBuilder;
impl Session { pub fn builder() -> SessionBuilder { SessionBuilder } }
impl SessionBuilder { pub fn build(self) -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient(build = builder)]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Cart,
}
