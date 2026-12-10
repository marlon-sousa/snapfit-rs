use snapfit::container;
pub struct Config;
impl Config { pub fn build() -> Self { Self } }
pub struct Session;
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }

#[container]
pub struct Shop {
    #[singleton(build = constructor(build))]
    config: Config,
    #[transient(deps = [config])]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
