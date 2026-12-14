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
pub struct Till;
impl Till { pub fn new(_c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(build = builder, deps = [first = session, second = session])]
    cart: Cart,
    #[transient(deps = [cart])]
    till: Till,
}
