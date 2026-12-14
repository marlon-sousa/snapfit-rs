use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub async fn load() -> Self { Self } }
pub struct Mailer;
impl Mailer { pub async fn new(_config: Config) -> Self { Self } }
pub struct Session;
impl Session { pub async fn new(_config: Config) -> Self { Self } }
pub struct Cart;
impl Cart { pub fn new(_session: Session) -> Self { Self } }

#[container(concurrent_build = true)]
pub struct App {
    #[singleton(async = true, build = constructor(load))]
    config: Config,
    #[singleton(async = true, deps = [config])]
    mailer: Arc<Mailer>,
    #[transient(async = true, deps = [config])]
    session: Session,
    #[transient(deps = [session])]
    cart: Cart,
}
