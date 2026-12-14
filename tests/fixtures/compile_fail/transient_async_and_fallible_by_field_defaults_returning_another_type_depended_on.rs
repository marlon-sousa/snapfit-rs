use snapfit::container;
#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") }
}
impl std::error::Error for Closed {}
pub struct Session;
impl Session { pub async fn new() -> Result<u32, Closed> { Ok(1) } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
#[container(field_defaults(async = true, fallible = true))]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(async = false, fallible = false, deps = [session])]
    cart: Cart,
    #[transient(async = false, fallible = false, deps = [session, cart])]
    till: Till,
}
