use std::sync::Arc;

use snapfit::container;

#[derive(Default)]
pub struct Clock;

pub struct Database {
    pub url: String,
}

impl Database {
    pub async fn new(_clock: Arc<Clock>) -> Self {
        Self {
            url: "db.example".to_owned(),
        }
    }
}

pub struct Cache {
    pub size: usize,
}

#[derive(bon::Builder)]
pub struct Mailer {
    pub database: Arc<Database>,
    pub cache: Arc<Cache>,
}

#[derive(bon::Builder)]
pub struct Letter {
    pub mailer: Arc<Mailer>,
}

pub struct Greeting {
    pub text: String,
}

#[container]
pub struct Office {
    #[singleton(build = default)]
    clock: Arc<Clock>,

    #[singleton(deps = [clock], async = true)]
    database: Arc<Database>,

    #[singleton(deps = [database], async = true, build = factory)]
    cache: Arc<Cache>,

    #[singleton(deps = [database, cache], build = builder)]
    mailer: Arc<Mailer>,

    #[transient(deps = [mailer], build = builder)]
    letter: Letter,

    #[transient(deps = [database], context = &str, async = true, build = factory)]
    greeting: Greeting,
}

impl OfficeFactories for Office {
    async fn build_cache(inputs: OfficeCacheInputs) -> Arc<Cache> {
        Arc::new(Cache {
            size: inputs.database.url.len(),
        })
    }

    async fn build_greeting(inputs: OfficeGreetingInputs<'_>) -> Greeting {
        Greeting {
            text: format!("{} from {}", inputs.context, inputs.database.url),
        }
    }
}

pub async fn open_and_greet(guest: &str) -> (Letter, Greeting) {
    let office = Office::new().await;
    (office.get_letter(), office.get_greeting(guest).await)
}
