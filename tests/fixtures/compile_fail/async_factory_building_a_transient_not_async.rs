use snapfit::container;

pub struct Basket;

#[container]
pub struct Kitchen {
    #[transient(build = factory)]
    basket: Basket,
}

impl KitchenFactories for Kitchen {
    async fn build_basket(_inputs: KitchenBasketInputs) -> Basket {
        Basket
    }
}
