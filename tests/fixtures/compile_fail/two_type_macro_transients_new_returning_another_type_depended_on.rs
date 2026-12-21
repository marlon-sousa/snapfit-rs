use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Basket;
impl Basket { pub fn new() -> u64 { 1 } }
pub struct Till;
impl Till { pub fn new(_s: Session, _b: Basket) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
macro_rules! basket_type { () => { Basket }; }
#[container]
pub struct Shop {
    #[transient]
    session: session_type!(),
    #[transient]
    basket: basket_type!(),
    #[transient(deps = [session, basket])]
    till: Till,
}
