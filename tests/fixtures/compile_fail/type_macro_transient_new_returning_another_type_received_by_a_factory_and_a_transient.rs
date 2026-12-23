use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
macro_rules! session_type { () => { Session }; }
pub struct Cart;
pub struct Till;
impl Till { pub fn new(_s: Session) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    session: session_type!(),
    #[transient(build = factory, deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Till,
}
impl ShopFactories for Shop { fn build_cart(_i: ShopCartInputs) -> Cart { Cart } }
