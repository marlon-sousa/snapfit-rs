use snapfit::container;
pub struct Config;
impl Config { pub fn build() -> Self { Self } }
pub struct Prices;
impl Prices { pub fn build() -> Self { Self } }
pub struct Lone;
impl Lone { pub fn build() -> Self { Self } }
pub struct Session;
impl Session { pub fn new(_c: Config, _p: Prices) -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session, _p: Prices) -> Self { Self } }

#[container]
pub struct Shop {
    #[singleton(build = constructor(build))]
    config: Config,
    #[singleton(build = constructor(build))]
    prices: Prices,
    #[singleton(build = constructor(build))]
    lone: Lone,
    #[transient(deps = [config, prices])]
    session: Session,
    #[transient(deps = [session, prices])]
    cart: Cart,
}
