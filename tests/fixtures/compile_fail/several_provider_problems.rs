use std::sync::Arc;
use snapfit::container;

pub struct Cart;
pub struct Bag;
pub struct Till;

#[container]
pub struct Shop {
    #[transient]
    cart: Cart,

    #[singleton(fallible = true, build = constructor(open))]
    cart_provider: Arc<Till>,

    #[transient]
    bag: Bag,

    #[transient]
    bag_provider: Bag,

    #[singleton(deps = [drawer])]
    till: Arc<Till>,
}
