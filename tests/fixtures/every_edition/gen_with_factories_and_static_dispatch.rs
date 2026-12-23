use std::sync::Arc;

use snapfit::{container, static_dispatch};

#[static_dispatch]
pub trait Counter {
    fn gen(&self, gen: u8) -> u8;
}

#[derive(Clone)]
pub struct Config;

impl Config {
    pub fn gen() -> Self {
        Self
    }
}

impl Counter for Config {
    fn gen(&self, gen: u8) -> u8 {
        gen
    }
}

pub struct Report(pub Arc<Config>);

#[container(field_defaults(leaf_build = constructor(gen)))]
#[static_dispatch_for(Counter as Count)]
pub struct Reports {
    #[singleton(build = factory)]
    gen: Arc<Config>,

    #[singleton(implementation = Config)]
    counter: Count,

    #[transient(deps = [gen], build = factory)]
    report: Report,
}

impl ReportsFactories for Reports {
    fn build_gen(_: ReportsGenInputs) -> Arc<Config> {
        Arc::new(Config)
    }

    fn build_report(inputs: ReportsReportInputs) -> Report {
        Report(inputs.gen)
    }
}
