use snapfit::container;
pub struct Session;
impl Session { pub async fn new() -> u32 { 1 } }
pub struct Cart;
impl Cart { pub async fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }
macro_rules! shop {
    ($session:ident: $ty:ty, $cart:ty) => {
        #[container(concurrent_build = true)]
        pub struct Shop {
            #[transient(async = true)]
            $session: $ty,
            #[transient(deps = [session], async = true)]
            cart: $cart,
            #[transient(deps = [session, cart])]
            till: Till,
        }
    };
}
shop!(session: Session, Cart);
