use snapfit::container;
pub struct Session;
#[derive(Debug)]
pub struct Closed;
impl std::fmt::Display for Closed { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("closed") } }
impl std::error::Error for Closed {}
impl Session { pub async fn open() -> Result<Self, Closed> { Ok(Self) } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(fallible = true, build = constructor(open))]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
