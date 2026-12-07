use std::sync::Arc;
use snapfit::container;

pub struct Cart;
pub struct CartProvider;

#[container]
pub struct Shop {
    #[transient]
    cart: Cart,

    #[singleton]
    cart_provider: Arc<CartProvider>,
}
