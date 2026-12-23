use snapfit::container;
use std::sync::Arc;

#[container(concurrent_build = true)]
pub struct Shop {
    #[singleton(build = default)]
    log: Arc<Loger>,

    #[singleton(build = constructor(open))]
    disk: Arc<Dsk>,

    #[singleton(build = builder)]
    mail: Arc<Mailr>,

    #[singleton(build = factory)]
    clock: Arc<Clok>,

    #[singleton(async = true, fallible = true, deps = [log])]
    db: Arc<Databse>,

    #[singleton(build = default)]
    cache: Arc<Option<Cach>>,

    #[singleton]
    route: Arc<std::Rout>,

    #[transient(deps = [log, disk])]
    till: Arc<Tll>,
}

impl ShopFactories for Shop {
    fn build_clock(_inputs: ShopClockInputs) -> Arc<Clok> {
        todo!()
    }
}
