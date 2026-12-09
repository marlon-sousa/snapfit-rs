//! The containers the scenarios about contexts open, and what they got,
//! kept apart from the rest of the world.

use cucumber::Parameter;
use strum::EnumString;

use crate::context_containers::callbacks::GreetingDesk;
use crate::context_containers::queries::{Matcher, Query, Search, SearchDesk};
use crate::context_containers::reports::{Filter, Report, ReportDesk, ReportRequest};
use crate::context_containers::written_by_a_macro::{BothContextsDesk, SummaryContextDesk};

/// The context types a macro_rules! is passed to write a desk with, as a
/// scenario names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Parameter)]
#[param(
    name = "written_contexts",
    regex = "the summary's context alone|both contexts"
)]
pub enum WrittenContexts {
    #[strum(serialize = "the summary's context alone")]
    SummaryContextAlone,
    #[strum(serialize = "both contexts")]
    BothContexts,
}

#[derive(Default)]
pub struct ContextRuns {
    report_desk: Option<ReportDesk>,
    search_desk: Option<SearchDesk>,
    request: Option<ReportRequest>,
    filter: Option<Filter>,
    report: Option<Report>,
    matcher: Option<Matcher>,
    search: Option<Search>,
    macro_filter: Option<Filter>,
    greeting_desk: Option<GreetingDesk>,
}

impl ContextRuns {
    pub fn open_report_desk(&mut self) {
        self.report_desk = Some(ReportDesk::new());
    }

    pub fn report_desk(&self) -> &ReportDesk {
        self.report_desk
            .as_ref()
            .expect("the report desk must be opened before it is used")
    }

    pub fn get_filter(&mut self, request: ReportRequest) {
        self.filter = Some(self.report_desk().get_filter(&request));
        self.request = Some(request);
    }

    pub fn get_report(&mut self, request: ReportRequest) {
        self.report = Some(self.report_desk().get_report(&request));
    }

    pub fn request(&self) -> &ReportRequest {
        self.request
            .as_ref()
            .expect("a request must be passed before it is checked")
    }

    pub fn filter(&self) -> &Filter {
        self.filter
            .as_ref()
            .expect("a filter must be got before it is checked")
    }

    pub fn report(&self) -> &Report {
        self.report
            .as_ref()
            .expect("a report must be got before it is checked")
    }

    pub fn open_search_desk(&mut self) {
        self.search_desk = Some(SearchDesk::new());
    }

    fn search_desk(&self) -> &SearchDesk {
        self.search_desk
            .as_ref()
            .expect("the search desk must be opened before it is used")
    }

    pub fn get_matcher(&mut self, query: &str) {
        let query = Query::new(query);
        self.matcher = Some(self.search_desk().get_matcher(query));
    }

    pub fn get_search(&mut self, query: &str) {
        let query = Query::new(query);
        self.search = Some(self.search_desk().get_search(query));
    }

    pub fn matcher(&self) -> &Matcher {
        self.matcher
            .as_ref()
            .expect("a matcher must be got before it is checked")
    }

    pub fn search(&self) -> &Search {
        self.search
            .as_ref()
            .expect("a search must be got before it is checked")
    }

    /// Opens the desk a macro writes with the contexts `written` names, and
    /// gets its summary for a request of customer Ada, keeping the
    /// summary's filter.
    pub fn summarise_through_macro_desk(&mut self, written: WrittenContexts) {
        let request = ReportRequest {
            customer: "Ada".to_string(),
            month: 1,
        };
        let summary = match written {
            WrittenContexts::SummaryContextAlone => SummaryContextDesk::new().get_summary(&request),
            WrittenContexts::BothContexts => BothContextsDesk::new().get_summary(&request),
        };
        self.macro_filter = Some(summary.filter);
    }

    pub fn macro_filter(&self) -> &Filter {
        self.macro_filter
            .as_ref()
            .expect("a macro desk's summary must be got before it is checked")
    }

    pub fn open_greeting_desk(&mut self) {
        self.greeting_desk = Some(GreetingDesk::new());
    }

    pub fn greeting_desk(&self) -> &GreetingDesk {
        self.greeting_desk
            .as_ref()
            .expect("the greeting desk must be opened before it is used")
    }
}
