//! A container written with snapfit's words as raw identifiers, which rustc
//! reads as the plain words: each attribute, each build word and each key
//! of `builder(...)`, that snapfit must read as the plain one.

use std::sync::Arc;

#[snapfit::r#static_dispatch]
pub trait Database {
    fn source(&self) -> &'static str;
}

#[derive(Default, Clone)]
pub struct MySql;

impl Database for MySql {
    fn source(&self) -> &'static str {
        "mysql"
    }
}

#[derive(Default)]
pub struct Config;

pub struct Orders {
    config: Arc<Config>,
}

impl Orders {
    pub fn open(config: Arc<Config>) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }
}

pub struct Report {
    pub config: Arc<Config>,
}

#[bon::bon]
impl Report {
    #[builder(start_fn = begin, finish_fn = done)]
    pub fn create(config: Arc<Config>) -> Self {
        Self { config }
    }
}

#[snapfit::r#container]
#[r#static_dispatch_for(Database as Db)]
pub struct Shop {
    #[r#singleton(build = r#default)]
    config: Arc<Config>,
    #[r#transient(deps = [config], build = r#constructor(open))]
    orders: Arc<Orders>,
    #[r#singleton(deps = [config], build = r#builder(r#start = begin, r#finish = done))]
    report: Arc<Report>,
    #[singleton(implementation = MySql, build = r#default)]
    db: Db,
}

pub fn source() -> &'static str {
    let shop = Shop::new();
    let _ = shop.get_orders().config();
    let _ = &shop.get_report().config;
    shop.get_db().source()
}
