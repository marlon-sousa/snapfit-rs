//! Service: the domain's decisions about a declared container or dispatched
//! trait, and the services that run them.

mod concurrency;
mod context_rules;
mod declaration_rules;
mod derive_container;
mod dispatch_rules;
mod dispatch_trait;
mod error_rules;
mod execution;
mod fallibility;
mod feature_gate;
mod field_defaults;
mod forwarding;
mod leaf;
mod provider_names;
mod repeats;
mod resolver;
mod static_dispatch;

pub(crate) use derive_container::plan_container;
pub(crate) use dispatch_trait::plan_dispatch;
pub(crate) use static_dispatch::fallback_dispatched_types;
