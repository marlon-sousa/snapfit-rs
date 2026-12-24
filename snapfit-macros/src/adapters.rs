//! Adapter: the two ends of the macros, reading the user's struct or trait and
//! writing the generated code and diagnostics.

mod inbound;
mod outbound;
mod syntax;

#[cfg(test)]
pub(crate) use inbound::parsed_attribute;
pub(crate) use inbound::{
    OtherContainer, other_containers, parse_attribute, read_dispatch_attribute,
    read_readable_parts, readable_runtime_path,
};
pub(crate) use outbound::{
    Origins, TraitOrigins, emit_container, emit_dispatch_impls, emit_fallback_aliases,
    emit_trait_definition, fallback_struct,
};
pub(crate) use syntax::ContainerPaths;
