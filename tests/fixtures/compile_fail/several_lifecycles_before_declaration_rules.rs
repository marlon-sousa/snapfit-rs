use std::sync::Arc;
use snapfit::container;

#[derive(Default)]
pub struct Config;
pub struct Ctx;

#[container]
pub struct App {
    #[singleton(context = Ctx, fallible = maybe)]
    #[transient(context = &mut Ctx)]
    config: Arc<Config>,
}
