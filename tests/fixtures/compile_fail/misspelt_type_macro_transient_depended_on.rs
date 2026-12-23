use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Card;
impl Card { pub fn new(_s: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
#[container]
pub struct Shop {
    #[transient]
    session: sesion_type!(),
    #[transient(deps = [session])]
    card: Card,
    #[transient(deps = [session])]
    till: Card,
}
