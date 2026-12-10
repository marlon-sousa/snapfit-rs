//! One factory awaited and one not, in the same trait, and a sync singleton
//! built from both.

use std::sync::Arc;

use snapfit::container;

use crate::services::Config;

pub struct Pantry {
    pub config: Arc<Config>,
    pub shelves: u32,
}

impl Pantry {
    pub async fn stock(config: Arc<Config>) -> Self {
        Self {
            config,
            shelves: count_shelves().await,
        }
    }
}

async fn count_shelves() -> u32 {
    12
}

pub struct Menu {
    pub dishes: Vec<&'static str>,
}

pub struct Chef {
    pub pantry: Arc<Pantry>,
    pub menu: Arc<Menu>,
}

impl Chef {
    pub fn new(pantry: Arc<Pantry>, menu: Arc<Menu>) -> Self {
        Self { pantry, menu }
    }
}

#[container]
pub struct Kitchen {
    #[singleton]
    config: Arc<Config>,

    #[singleton(deps = [config], async = true, build = factory)]
    pantry: Arc<Pantry>,

    #[singleton(build = factory)]
    menu: Arc<Menu>,

    #[singleton(deps = [pantry, menu])]
    chef: Arc<Chef>,
}

impl KitchenFactories for Kitchen {
    async fn build_pantry(inputs: KitchenPantryInputs) -> Arc<Pantry> {
        Arc::new(Pantry::stock(inputs.config).await)
    }

    fn build_menu(_inputs: KitchenMenuInputs) -> Arc<Menu> {
        Arc::new(Menu {
            dishes: vec!["soup", "bread"],
        })
    }
}
