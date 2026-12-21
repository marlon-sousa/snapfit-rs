use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Card;
impl Card { pub fn new(_s: Session) -> Self { Self } }
macro_rules! wrong_type { () => { Sesion }; }
#[container]
pub struct Shop {
    #[transient]
    session: wrong_type!(),
    #[transient(deps = [session])]
    card: Card,
    #[transient(deps = [session])]
    till: Card,
}
