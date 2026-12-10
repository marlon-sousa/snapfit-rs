use snapfit::container;
pub struct Session;
impl Session { pub async fn open() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(build = constructor(open))]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
