use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
pub struct CartBuilder;
impl Cart { pub fn builder() -> CartBuilder { CartBuilder } }
impl CartBuilder {
    pub fn first(self, _s: Session) -> Self { self }
    pub fn second(self, _s: Session) -> Self { self }
    pub fn build(self) -> Cart { Cart }
}
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient]
    session: session_type!(),
    #[transient(deps = [first = session, second = session], build = builder)]
    cart: Cart,
}
