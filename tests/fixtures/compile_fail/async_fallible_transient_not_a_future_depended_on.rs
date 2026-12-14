//! An async, fallible transient whose new is no future, received by two
//! transients: one error, at its async.
pub struct Session;
impl Session { pub fn new() -> Result<Self, String> { Ok(Self) } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session) -> Self { Self } }
#[snapfit::container]
pub struct Shop {
    #[transient(async = true, fallible = true)]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session])]
    till: Till,
}
