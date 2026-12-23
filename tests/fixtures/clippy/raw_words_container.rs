//! A container written with snapfit's words as raw identifiers, which rustc
//! reads as the plain words: each attribute, each setting's name, each
//! build word and each key of `builder(...)`, that snapfit must read as the
//! plain one.

use std::sync::Arc;

#[snapfit::r#static_dispatch]
pub trait Database {
    fn source(&self) -> &'static str;
}

#[derive(Default, Clone)]
pub struct MySql;

#[derive(Default, Clone)]
pub struct Memory;

impl Database for Memory {
    fn source(&self) -> &'static str {
        "memory"
    }
}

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

#[snapfit::r#container(r#field_defaults(r#leaf_build = r#default))]
#[r#static_dispatch_for(Database as Db)]
#[r#extend_static_dispatch(Db, [Memory])]
pub struct Shop {
    #[r#singleton]
    config: Arc<Config>,
    #[r#transient(r#deps = [config], r#build = r#constructor(open))]
    orders: Arc<Orders>,
    #[r#singleton(r#deps = [config], r#build = r#builder(r#start = begin, r#finish = done))]
    report: Arc<Report>,
    #[singleton(r#implementation = MySql, r#fallible = false)]
    db: Db,
}

pub fn source() -> &'static str {
    let shop = Shop::new();
    let _ = shop.get_orders().config();
    let _ = &shop.get_report().config;
    shop.get_db().source()
}
