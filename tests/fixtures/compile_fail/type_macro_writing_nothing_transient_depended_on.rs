use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Card;
impl Card { pub fn new(_s: Session) -> Self { Self } }
macro_rules! nothing { () => {}; }
#[container]
pub struct Shop {
    #[transient]
    session: nothing!(),
    #[transient(deps = [session])]
    card: Card,
    #[transient(deps = [session])]
    till: Card,
}
