//! A container that writes a type raw in one place and plain in another,
//! `r#Memory` beside `Memory` and `&r#Request` beside `&Request`, which
//! rustc reads as one type, and so must snapfit: the dispatched type holds
//! `Memory` once, and the report receives a fresh filter made with its own
//! request, not the filter's provider.

use snapfit::container;

#[snapfit::static_dispatch]
pub trait Database {
    fn source(&self) -> &'static str;
}

#[derive(Default, Clone)]
pub struct Memory;

impl Database for Memory {
    fn source(&self) -> &'static str {
        "memory"
    }
}

pub struct Request {
    pub customer: String,
}

pub struct Filter {
    pub customer: String,
}

pub struct Report {
    pub filter: Filter,
}

impl Report {
    pub fn new(filter: Filter) -> Self {
        Self { filter }
    }
}

#[container]
#[static_dispatch_for(Database as Db)]
#[extend_static_dispatch(Db, [r#Memory])]
pub struct Desk {
    #[singleton(implementation = Memory, build = default)]
    db: Db,
    #[transient(context = &r#Request, build = factory)]
    filter: Filter,
    #[transient(deps = [filter], context = &Request)]
    report: Report,
}

impl DeskFactories for Desk {
    fn build_filter(inputs: DeskFilterInputs<'_>) -> Filter {
        Filter {
            customer: inputs.context.customer.clone(),
        }
    }
}

pub fn customer() -> String {
    let desk = Desk::new();
    let request = Request {
        customer: desk.get_db().source().to_owned(),
    };
    desk.get_report(&request).filter.customer
}
