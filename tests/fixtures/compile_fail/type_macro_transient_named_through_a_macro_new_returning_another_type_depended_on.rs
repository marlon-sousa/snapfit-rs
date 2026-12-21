use snapfit::container;
pub struct Session;
impl Session { pub fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
macro_rules! session_type { () => { Session }; }
macro_rules! shop {
    ($field:ident) => {
        #[container]
        pub struct Shop {
            #[transient]
            $field: session_type!(),
            #[transient(deps = [$field])]
            cart: Cart,
            #[transient(deps = [$field])]
            till: Cart,
        }
    };
}
shop!(r#session);
