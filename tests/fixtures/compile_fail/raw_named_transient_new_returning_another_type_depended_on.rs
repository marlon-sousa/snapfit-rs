use snapfit::container;
pub struct Kind;
impl Kind { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_k: Kind) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_k: Kind, _c: Cart) -> Self { Self } }
#[container]
pub struct Shop {
    #[transient]
    r#type: Kind,
    #[transient(deps = [r#type])]
    cart: Cart,
    #[transient(deps = [r#type, cart])]
    till: Till,
}
