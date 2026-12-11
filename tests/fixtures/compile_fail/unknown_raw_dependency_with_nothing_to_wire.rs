use std::sync::Arc;
use snapfit::container;

pub struct Database;

#[container]
pub struct App {
    #[singleton(deps = [r#missing])]
    r#db: Arc<Database>,
}
