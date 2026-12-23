use std::sync::Arc;

use snapfit::container;

pub struct Config;

impl Config {
    pub fn r#gen() -> Self {
        Self
    }
}

pub struct Report(pub Arc<Config>);

impl Report {
    pub fn builder() -> ReportBuilder {
        ReportBuilder
    }
}

pub struct ReportBuilder;

impl ReportBuilder {
    pub fn r#gen(self, config: Arc<Config>) -> FilledReportBuilder {
        FilledReportBuilder(config)
    }
}

pub struct FilledReportBuilder(Arc<Config>);

impl FilledReportBuilder {
    pub fn build(self) -> Report {
        Report(self.0)
    }
}

#[container(field_defaults(leaf_build = constructor(gen)))]
pub struct Reports {
    #[singleton]
    r#gen: Arc<Config>,

    #[singleton(deps = [gen], build = builder)]
    report: Arc<Report>,
}
