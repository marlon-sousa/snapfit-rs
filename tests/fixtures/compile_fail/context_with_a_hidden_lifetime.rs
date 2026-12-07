use snapfit::container;

pub struct ReportRequest<'a> {
    pub customer: &'a str,
}

pub struct Report;

#[container]
pub struct Desk {
    #[transient(context = &ReportRequest, build = factory)]
    report: Report,
}

impl DeskFactories for Desk {
    fn build_report(_inputs: DeskReportInputs<'_>) -> Report {
        Report
    }
}
