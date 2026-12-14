use snapfit::container;
pub struct Config;
impl Config { pub fn build() -> Self { Self } }
pub struct Session;
impl Session { pub fn new(_c: Config) -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }
pub struct Till;
impl Till { pub fn new(_s: Session, _c: Cart) -> Self { Self } }

#[container]
pub struct Shop {
    #[singleton(build = constructor(build))]
    config: Config,
    #[transient(deps = [config])]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
    #[transient(deps = [session, cart])]
    till: Till,
}
