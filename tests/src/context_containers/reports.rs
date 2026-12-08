//! A report desk whose transients take the request being served, borrowed:
//! a factory reads it, an auto transient passes it on to its own
//! dependencies, a leaf drops it, and a region borrowed for `'static` is
//! handed to a factory whose inputs have no lifetime.

use std::sync::Arc;

use snapfit::container;

pub struct DeskConfig {
    pub desk_name: &'static str,
}

impl DeskConfig {
    pub fn new() -> Self {
        Self {
            desk_name: "Ledger desk",
        }
    }
}

/// What the caller asks for, passed by reference to every getter.
pub struct ReportRequest {
    pub customer: String,
    pub month: u8,
}

/// The rows a report keeps, chosen from the request.
pub struct Filter {
    pub customer: String,
}

/// Which page of the report the request asks for.
pub struct Page {
    pub month: u8,
}

pub struct Report {
    pub title: String,
    pub filter: Filter,
    pub page: Page,
}

impl Report {
    pub fn new(config: Arc<DeskConfig>, filter: Filter, page: Page) -> Self {
        Self {
            title: format!("{} report", config.desk_name),
            filter,
            page,
        }
    }
}

/// A leaf built by its own `new`, which receives no context.
pub struct Stamp {
    pub text: &'static str,
}

impl Stamp {
    pub fn new() -> Self {
        Self { text: "approved" }
    }
}

pub struct Region {
    pub code: &'static str,
}

pub static EUROPE: Region = Region { code: "EU" };

pub struct Tax {
    pub region: &'static str,
}

#[container]
pub struct ReportDesk {
    #[singleton]
    config: Arc<DeskConfig>,

    #[transient(context = &ReportRequest, build = factory)]
    filter: Filter,

    #[transient(context = &'_ ReportRequest, build = factory)]
    page: Page,

    // Built by Report::new, which takes no request: the getter passes it on.
    #[transient(deps = [config, filter, page], context = &ReportRequest)]
    report: Report,

    #[transient(context = &ReportRequest)]
    stamp: Stamp,

    #[transient(context = &'static Region, build = factory)]
    tax: Tax,
}

impl ReportDeskFactories for ReportDesk {
    fn build_filter(inputs: ReportDeskFilterInputs<'_>) -> Filter {
        Filter {
            customer: inputs.context.customer.clone(),
        }
    }

    fn build_page(inputs: ReportDeskPageInputs<'_>) -> Page {
        Page {
            month: inputs.context.month,
        }
    }

    fn build_tax(inputs: ReportDeskTaxInputs) -> Tax {
        let region: &'static Region = inputs.context;
        Tax {
            region: region.code,
        }
    }
}
