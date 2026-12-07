//! Desks a `macro_rules!` writes from the context types it is passed, so
//! that a context type wrapped in the macro's group is compared with one
//! written by hand, or with another the macro wraps, as if both were typed
//! by hand.

use snapfit::container;

use super::reports::{Filter, ReportRequest};

pub struct Summary {
    pub filter: Filter,
}

impl Summary {
    pub fn new(filter: Filter) -> Self {
        Self { filter }
    }
}

/// A desk whose summary's context is the type the macro is passed, and
/// whose filter's context is written by hand.
macro_rules! summary_context_desk {
    ($desk:ident, $factories:ident, $inputs:ident, $summary:ty) => {
        #[container]
        pub struct $desk {
            #[transient(context = &ReportRequest, build = factory)]
            filter: Filter,

            #[transient(deps = [filter], context = $summary)]
            summary: Summary,
        }

        impl $factories for $desk {
            fn build_filter(inputs: $inputs<'_>) -> Filter {
                Filter {
                    customer: inputs.context.customer.clone(),
                }
            }
        }
    };
}

/// A desk whose two contexts are both the type the macro is passed.
macro_rules! both_contexts_desk {
    ($desk:ident, $factories:ident, $inputs:ident, $context:ty) => {
        #[container]
        pub struct $desk {
            #[transient(context = $context, build = factory)]
            filter: Filter,

            #[transient(deps = [filter], context = $context)]
            summary: Summary,
        }

        impl $factories for $desk {
            fn build_filter(inputs: $inputs<'_>) -> Filter {
                Filter {
                    customer: inputs.context.customer.clone(),
                }
            }
        }
    };
}

summary_context_desk!(
    SummaryContextDesk,
    SummaryContextDeskFactories,
    SummaryContextDeskFilterInputs,
    &ReportRequest
);
both_contexts_desk!(
    BothContextsDesk,
    BothContextsDeskFactories,
    BothContextsDeskFilterInputs,
    &ReportRequest
);
