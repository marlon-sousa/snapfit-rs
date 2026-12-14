//! A container a macro_rules! writes, passing the async word's value, whose
//! async transient is built by no future and received by two transients:
//! one error, at its async.
pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session) -> Self { Self } }
macro_rules! shop {
    ($asynchrony:literal) => {
        #[snapfit::container]
        pub struct Shop {
            #[transient(async = $asynchrony)]
            session: Session,
            #[transient(deps = [session])]
            cart: Cart,
            #[transient(deps = [session])]
            till: Till,
        }
    };
}
shop!(true);
