use snapfit::container;
pub struct Request;
pub struct Session;
impl Session { pub async fn new() -> Result<u32, std::io::Error> { Ok(1) } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient(async = true, fallible = true, error = std::io::Error, context = &Request)]
    session: session_type!(),
    #[transient(context = &Request, deps = [session])]
    cart: Cart,
    #[transient(context = &Request, deps = [session, cart])]
    till: Till,
}
