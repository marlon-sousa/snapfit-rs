use std::sync::Arc;
use snapfit::container;

pub struct Config;
impl Config { pub async fn load() -> Self { Self } }
pub struct Mailer;
impl Mailer { pub fn new(_config: Config) -> Self { Self } }

#[container(concurrent_build = true)]
pub struct App {
    #[singleton(async = true, build = constructor(load))]
    config: Config,
    #[singleton(deps = [config])]
    mailer: Arc<Mailer>,
}
