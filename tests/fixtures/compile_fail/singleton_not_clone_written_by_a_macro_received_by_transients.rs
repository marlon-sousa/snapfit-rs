use snapfit::container;
pub struct Config;
impl Config { pub fn build() -> Self { Self } }
pub struct Session;
impl Session { pub fn new(_c: Config) -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_s: Session) -> Self { Self } }

macro_rules! shop {
    ($config:ty) => {
        #[container]
        pub struct Shop {
            #[singleton(build = constructor(build))]
            config: $config,
            #[transient(deps = [config])]
            session: Session,
            #[transient(deps = [session])]
            cart: Cart,
        }
    };
}

shop!(Config);
