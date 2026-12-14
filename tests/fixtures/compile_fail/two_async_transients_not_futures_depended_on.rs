//! Two async transients built by no future, both received by two
//! transients: one error at each one's async.
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Clock;
impl Clock { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _c: Clock) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Clock) -> Self { Self } }
#[snapfit::container]
pub struct Shop {
    #[transient(async = true)]
    session: Session,
    #[transient(async = true)]
    clock: Clock,
    #[transient(deps = [session, clock])]
    cart: Cart,
    #[transient(deps = [session, clock])]
    till: Till,
}
