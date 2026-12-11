use std::sync::Arc;
use snapfit::container;

pub struct Database;

#[container]
pub struct App {
    #[singleton(deps = [zeta, alpha, zeta])]
    db: Arc<Database>,
}
