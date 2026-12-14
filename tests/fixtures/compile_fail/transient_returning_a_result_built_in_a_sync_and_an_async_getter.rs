use snapfit::container;
pub struct Clock;
impl Clock { pub fn new() -> Result<Clock, std::io::Error> { Ok(Clock) } }
pub struct Session;
impl Session { pub async fn new() -> Session { Session } }
pub struct Teller;
impl Teller { pub fn new(_s: Session, _c: Clock) -> Teller { Teller } }

#[container]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[transient]
    clock: Clock,
    #[transient(deps = [session, clock])]
    teller: Teller,
}
