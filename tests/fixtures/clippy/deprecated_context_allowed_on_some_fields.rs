//! Containers whose fields receive one context of a deprecated type, which a
//! dependency allows in one and the dependent in the other: each field that
//! allows nothing still warns, once, at the context it names.

use snapfit::container;

#[deprecated]
#[derive(Clone)]
pub struct Order;

pub struct Cart;

pub struct Carts;

impl Carts {
    pub fn new(_first: Cart, _second: Cart) -> Self {
        Self
    }
}

#[container]
pub struct Shop {
    #[transient(build = factory, context = Order)]
    #[allow(deprecated)]
    first: Cart,
    #[transient(build = factory, context = Order)]
    second: Cart,
    #[transient(deps = [first, second], context = Order)]
    both: Carts,
}

#[allow(deprecated)]
impl ShopFactories for Shop {
    fn build_first(_inputs: ShopFirstInputs) -> Cart {
        Cart
    }

    fn build_second(_inputs: ShopSecondInputs) -> Cart {
        Cart
    }
}

#[container]
pub struct Store {
    #[transient(build = factory, context = Order)]
    first: Cart,
    #[transient(build = factory, context = Order)]
    second: Cart,
    #[transient(deps = [first, second], context = Order)]
    #[allow(deprecated)]
    both: Carts,
}

#[allow(deprecated)]
impl StoreFactories for Store {
    fn build_first(_inputs: StoreFirstInputs) -> Cart {
        Cart
    }

    fn build_second(_inputs: StoreSecondInputs) -> Cart {
        Cart
    }
}
