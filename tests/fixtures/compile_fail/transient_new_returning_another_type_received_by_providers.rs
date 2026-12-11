use std::sync::Arc;
use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Desk;
impl Desk { pub fn new(_s: ShopSessionProvider) -> Self { Self } }
pub struct Till;
#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[singleton(deps = [session])]
    desk: Arc<Desk>,
    #[singleton(deps = [session], build = factory)]
    till: Arc<Till>,
}
impl ShopFactories for Shop {
    fn build_till(_inputs: ShopTillInputs) -> Arc<Till> { Arc::new(Till) }
}
