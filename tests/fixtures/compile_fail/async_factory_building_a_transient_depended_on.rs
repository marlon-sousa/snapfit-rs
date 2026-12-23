use snapfit::container;
pub struct Basket;
pub struct Bag;
impl Bag { pub fn new(_b: Basket) -> Self { Self } }
#[container]
pub struct Kitchen {
    #[transient(build = factory)]
    basket: Basket,
    #[transient(deps = [basket])]
    bag: Bag,
}
impl KitchenFactories for Kitchen {
    async fn build_basket(_inputs: KitchenBasketInputs) -> Basket { Basket }
}
