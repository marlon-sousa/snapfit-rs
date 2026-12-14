//! A deprecated container whose factories trait the user implements, which
//! warns at that `impl`, once, and nowhere in what snapfit writes.

pub struct Cart;

#[snapfit::container]
#[deprecated = "use Store"]
pub struct Shop {
    #[transient(build = factory)]
    cart: Cart,
}

impl ShopFactories for Shop {
    fn build_cart(_inputs: ShopCartInputs) -> Cart {
        Cart
    }
}
