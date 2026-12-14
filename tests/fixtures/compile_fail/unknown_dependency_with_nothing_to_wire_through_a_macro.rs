use std::sync::Arc;
use snapfit::container;

pub struct Database;

macro_rules! app {
    ($dependency:ident) => {
        #[container]
        pub struct App {
            #[singleton(deps = [$dependency])]
            db: Arc<Database>,
        }
    };
}

app!(missing);
