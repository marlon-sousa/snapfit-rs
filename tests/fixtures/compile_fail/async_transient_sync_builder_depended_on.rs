//! An async transient whose builder's finish is no future, received by two
//! transients: one error, at its async.
pub struct Session;
pub struct SessionBuilder;
impl Session { pub fn builder() -> SessionBuilder { SessionBuilder } }
impl SessionBuilder { pub fn build(self) -> Session { Session } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session) -> Self { Self } }
#[snapfit::container]
pub struct Shop {
    #[transient(async = true, build = builder)]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Till,
}
