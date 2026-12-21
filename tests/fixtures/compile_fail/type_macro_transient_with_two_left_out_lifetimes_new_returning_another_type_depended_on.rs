use snapfit::container;
pub struct Pair<'a, 'b> { pub a: &'a str, pub b: &'b str }
impl Pair<'_, '_> { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Pair<'_, '_>) -> Self { Self } }
macro_rules! pair_type { () => { Pair<'_, '_> }; }
#[container]
pub struct Shop {
    #[transient]
    pair: pair_type!(),
    #[transient(deps = [pair])]
    cart: Cart,
    #[transient(deps = [pair])]
    till: Cart,
}
