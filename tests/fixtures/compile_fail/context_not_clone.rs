use snapfit::container;

pub struct ReportRequest;

pub struct Filter;

pub struct Page;

pub struct Report;

impl Report {
    pub fn new(_filter: Filter, _page: Page) -> Self {
        Self
    }
}

#[container]
pub struct Desk {
    #[transient(context = ReportRequest, build = factory)]
    filter: Filter,

    #[transient(context = ReportRequest, build = factory)]
    page: Page,

    #[transient(deps = [filter, page], context = ReportRequest)]
    report: Report,
}

impl DeskFactories for Desk {
    fn build_filter(_inputs: DeskFilterInputs) -> Filter {
        Filter
    }

    fn build_page(_inputs: DeskPageInputs) -> Page {
        Page
    }
}
