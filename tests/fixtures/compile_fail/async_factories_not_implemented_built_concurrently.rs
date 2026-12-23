use snapfit::container;

#[derive(Clone)]
pub struct Pantry;

#[derive(Clone)]
pub struct Menu;

pub struct Order;

#[container(concurrent_build = true)]
pub struct Kitchen {
    #[singleton(async = true, build = factory)]
    pantry: Pantry,

    #[singleton(deps = [pantry], build = factory)]
    menu: Menu,

    #[transient(async = true, fallible = true, deps = [menu], build = factory)]
    order: Order,

    #[transient(async = true, deps = [order], build = factory)]
    r#type: Order,
}
