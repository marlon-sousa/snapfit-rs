//! A public library whose crate warns on every public item without a doc,
//! holding transients with owned, borrowed and `'static` contexts, passed
//! to a factory, passed on, cloned and dropped, none of whose generated
//! items may be reported.
#![warn(missing_docs)]

use std::sync::Arc;
use snapfit::container;

/// The settings of the desk.
#[derive(Default, Clone)]
pub struct Config;

/// The request a report is made for.
pub struct Request {
    /// The customer the report is about.
    pub customer: String,
}

/// The query a search runs, owned by each value made from it.
#[derive(Clone)]
pub struct Query {
    /// What is searched for.
    pub text: String,
}

/// A region every tax is made for.
pub struct Region;

/// The rows a report keeps.
pub struct Filter {
    /// The customer whose rows are kept.
    pub customer: String,
}

/// A report, built by its own `new`.
pub struct Report {
    /// The rows the report keeps.
    pub filter: Filter,
}

impl Report {
    /// A report of the rows `filter` keeps.
    pub fn new(_config: Arc<Config>, filter: Filter) -> Self {
        Self { filter }
    }
}

/// A stamp, which needs no request.
#[derive(Default)]
pub struct Stamp;

/// A match of a query.
pub struct Matcher {
    /// The query matched.
    pub query: Query,
}

/// A search, built from two matchers of one query.
pub struct Search {
    /// The first matcher.
    pub first: Matcher,
    /// The second matcher.
    pub second: Matcher,
}

impl Search {
    /// A search through both matchers.
    pub fn new(first: Matcher, second: Matcher) -> Self {
        Self { first, second }
    }
}

/// A tax for a region.
pub struct Tax;

/// The desk whose transients take a context.
#[container]
pub struct Desk {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[transient(context = &Request, build = factory)]
    filter: Filter,

    #[transient(deps = [config, filter], context = &Request)]
    report: Report,

    #[transient(context = &Request, build = default)]
    stamp: Stamp,

    #[transient(context = Query, build = factory)]
    first: Matcher,

    #[transient(context = Query, build = factory)]
    second: Matcher,

    #[transient(deps = [first, second], context = Query)]
    search: Search,

    #[transient(context = &'static Region, build = factory)]
    tax: Tax,
}

impl DeskFactories for Desk {
    fn build_filter(inputs: DeskFilterInputs<'_>) -> Filter {
        Filter {
            customer: inputs.context.customer.clone(),
        }
    }

    fn build_first(inputs: DeskFirstInputs) -> Matcher {
        Matcher {
            query: inputs.context,
        }
    }

    fn build_second(inputs: DeskSecondInputs) -> Matcher {
        Matcher {
            query: inputs.context,
        }
    }

    fn build_tax(_inputs: DeskTaxInputs) -> Tax {
        Tax
    }
}
