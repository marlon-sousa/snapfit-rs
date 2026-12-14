use snapfit::container;
pub struct Session;
pub struct SessionBuilder;
impl Session { pub fn builder() -> SessionBuilder { SessionBuilder } }
impl SessionBuilder { pub async fn build(self) -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient(
        async = true,
        build = builder
    )]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
