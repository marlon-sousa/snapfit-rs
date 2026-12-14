//! A transient async by field_defaults, built by no future, received by two
//! transients: one error, at the field's name.
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session) -> Self { Self } }
#[snapfit::container(field_defaults(async = true))]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(deps = [session], async = false)]
    cart: Cart,
    #[transient(deps = [session], async = false)]
    till: Till,
}
