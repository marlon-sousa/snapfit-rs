use snapfit::container;
#[derive(Debug)] pub struct Closed;
impl std::fmt::Display for Closed { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") } }
impl std::error::Error for Closed {}
pub struct Session;
impl Session { pub async fn new() -> Result<u32, Closed> { Ok(1) } }
pub struct Cart;
impl Cart { pub async fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true, fallible = true, error = Closed)]
    session: Session,
    #[transient(deps = [session], async = true)]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
