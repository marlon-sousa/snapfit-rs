use snapfit::container;
pub struct Cart;
impl Cart { pub fn new(_s: Vec<u8>) -> Self { Self } }
macro_rules! items_type { () => { Vec<_> }; }
#[container]
pub struct Shop {
    #[transient]
    items: items_type!(),
    #[transient(deps = [items])]
    cart: Cart,
}
