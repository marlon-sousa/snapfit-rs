//! A kitchen whose fields are all awaited unless they say otherwise: a recipe
//! book built at once, which says `async = false`, an oven that is a leaf
//! built by the container's `leaf_build = constructor(heat)`, awaited, and a
//! stove built by its own async `new`.

use std::sync::Arc;

use snapfit::container;

pub struct RecipeBook {
    pub recipes: u32,
}

impl RecipeBook {
    pub fn new() -> Self {
        Self { recipes: 12 }
    }
}

pub struct Oven {
    pub heated_by: &'static str,
}

impl Oven {
    pub async fn heat() -> Self {
        Self { heated_by: "heat" }
    }
}

pub struct Stove {
    pub oven: Arc<Oven>,
    pub book: Arc<RecipeBook>,
}

impl Stove {
    pub async fn new(oven: Arc<Oven>, book: Arc<RecipeBook>) -> Self {
        Self { oven, book }
    }
}

#[container(field_defaults(leaf_build = constructor(heat), async = true))]
pub struct Kitchen {
    #[singleton(async = false, build = constructor(new))]
    book: Arc<RecipeBook>,

    #[singleton]
    oven: Arc<Oven>,

    #[singleton(deps = [oven, book])]
    stove: Arc<Stove>,
}
