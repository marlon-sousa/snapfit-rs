use snapfit::container;

pub struct ReportRequest {
    pub customer: String,
}

pub struct Report<'a> {
    pub customer: &'a str,
}

#[container]
pub struct Desk {
    #[transient(context = &ReportRequest, build = factory)]
    report: Report<'_>,
}

impl DeskFactories for Desk {
    fn build_report(inputs: DeskReportInputs<'_>) -> Report<'_> {
        Report {
            customer: &inputs.context.customer,
        }
    }
}
