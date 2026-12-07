use std::sync::Arc;
use snapfit::container;

pub struct Cart;
pub struct Checkout;

#[container]
pub struct Shop {
    #[singleton(deps = [cart])]
    checkout: Arc<Checkout>,

    #[transient(deps = [checkout])]
    cart: Cart,
}
