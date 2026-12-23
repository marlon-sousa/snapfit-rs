use std::sync::Arc;
use snapfit::container;

pub struct Config;
pub struct Report;

#[container(field_defaults(leaf_build = r#factory))]
pub struct Shop {
    #[singleton]
    config: Arc<Config>,
    #[singleton(deps = [config], build = r#builder(r#strat = begin))]
    report: Arc<Report>,
    #[singleton(r#bulid = default)]
    ledger: Arc<Config>,
}
