//! A public library holding a public container whose factories trait has an
//! async method beside a plain one: rustc warns about an `async fn` in a
//! public trait written by hand, and must not about the one snapfit writes,
//! nor about any undocumented item (rustc 1.85 and 1.97).
#![warn(missing_docs)]

use std::sync::Arc;
use snapfit::container;

/// The goods in stock.
pub struct Pantry;

/// What the kitchen serves.
pub struct Menu;

/// A kitchen whose pantry is stocked asynchronously.
#[container]
pub struct Kitchen {
    #[singleton(async = true, build = factory)]
    pantry: Arc<Pantry>,

    #[singleton(build = factory)]
    menu: Arc<Menu>,
}

impl KitchenFactories for Kitchen {
    async fn build_pantry(_inputs: KitchenPantryInputs) -> Arc<Pantry> {
        Arc::new(Pantry)
    }

    fn build_menu(_inputs: KitchenMenuInputs) -> Arc<Menu> {
        Arc::new(Menu)
    }
}
