use snapfit::container;
pub struct Session;
impl Session { pub async fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
#[derive(Clone)] pub struct Keeper;
impl Keeper { pub async fn new(_p: ShopSessionProvider) -> Self { Self } }
#[derive(Clone)] pub struct Keeper2;
impl Keeper2 { pub async fn new(_p: ShopSessionProvider) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container(concurrent_build = true)]
pub struct Shop {
    #[transient(async = true)]
    session: session_type!(),
    #[transient(deps = [session])]
    cart: Cart,
    #[singleton(async = true, deps = [session])]
    keeper: Keeper,
    #[singleton(async = true, deps = [session])]
    keeper2: Keeper2,
}
