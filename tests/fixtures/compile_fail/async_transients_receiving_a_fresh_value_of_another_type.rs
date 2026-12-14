use snapfit::container;

pub struct Session;
impl Session { pub fn new() -> Self { Self } }
pub struct Cart;
impl Cart { pub async fn new(_session: u32) -> Self { Self } }
pub struct Pass;
impl Pass { pub async fn new() -> Self { Self } }
pub struct Gate;
impl Gate { pub async fn new(_pass: u32) -> Self { Self } }

#[container]
pub struct Shop {
    #[transient]
    session: Session,
    #[transient(async = true, deps = [session])]
    cart: Cart,
    #[transient(async = true)]
    pass: Pass,
    #[transient(async = true, deps = [pass])]
    gate: Gate,
}

#[container(concurrent_build = true)]
pub struct Store {
    #[transient(async = true)]
    pass: Pass,
    #[transient(async = true, deps = [pass])]
    gate: Gate,
}
