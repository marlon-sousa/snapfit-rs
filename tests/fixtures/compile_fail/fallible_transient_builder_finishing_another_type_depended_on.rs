use snapfit::container;
#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") }
}
impl std::error::Error for Closed {}
pub struct Session;
pub struct SessionBuilder;
impl Session { pub fn builder() -> SessionBuilder { SessionBuilder } }
impl SessionBuilder { pub fn build(self) -> Result<u32, Closed> { Ok(1) } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(
        fallible = true,
        build = builder
    )]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
