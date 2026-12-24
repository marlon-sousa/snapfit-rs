use std::sync::Arc;

use snapfit::container;

pub struct Config;

pub struct Report;

impl Report {
    pub fn builder() -> ReportBuilder {
        ReportBuilder
    }
}

pub struct ReportBuilder;

impl ReportBuilder {
    pub fn build(self) -> Report {
        Report
    }
}

#[container(field_defaults(leaf_build = constructor(gen)))]
pub struct Reports {
    #[singleton]
    r#gen: Arc<Config>,

    #[singleton(deps = [gen], build = builder)]
    report: Arc<Report>,
}
