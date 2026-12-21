use snapfit::container;
pub struct Session;
pub struct SessionBuilder;
impl Session { pub fn start() -> SessionBuilder { SessionBuilder } }
impl SessionBuilder { pub fn done(self) -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient(build = builder(start = start, finish = done))]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
    #[singleton(deps = [session])]
    keeper: Keeper,
}
#[derive(Clone)] pub struct Keeper;
impl Keeper { pub fn new(_p: ShopSessionProvider) -> Self { Self } }
