//! Handler: turns a macro's tokens into the declaration, has it planned, and
//! turns the plan, or every problem found, back into tokens: `#[container]`
//! here, `#[snapfit::static_dispatch]` in its submodule.

use proc_macro2::TokenStream;
use quote::quote;

use crate::adapters::{
    ContainerPaths, Origins, OtherContainer, emit_container, emit_fallback_aliases,
    fallback_struct, other_containers, parse_attribute, read_readable_parts, readable_runtime_path,
};
use crate::domain::{Accepted, DomainErrors};
use crate::use_cases::{fallback_dispatched_types, plan_container};

mod static_dispatch;

#[cfg(test)]
mod tests;

pub(crate) use static_dispatch::static_dispatch_attribute;

pub(crate) fn container_attribute(args: TokenStream, input: TokenStream) -> TokenStream {
    let item = match syn::parse2::<syn::ItemStruct>(input) {
        Ok(item) => item,
        Err(error) => return error.to_compile_error(),
    };
    let runtime = readable_runtime_path(&args);
    match parse_attribute(args.clone(), &item) {
        Ok(Accepted {
            value,
            refused: found,
        }) => Accepted::of(plan_container(&value), found)
            .and_then(Accepted::finish)
            .map_or_else(
                |errors| refused(&args, &item, &errors, &runtime),
                |plan| emit_container(&plan),
            ),
        Err(errors) => refused(&args, &item, &errors, &runtime),
    }
}

/// The errors of another `#[container]`'s settings, each at its setting, or
/// at the container when the attribute cannot be read as settings.
fn errors_of_other(other: &OtherContainer, item: &syn::ItemStruct) -> TokenStream {
    Origins::new(&other.args, item).compile_errors(&other.problems)
}

/// Every error, those of the settings of any other `#[container]` included,
/// the struct as written, and the alias of each type its readable dispatch
/// attributes declare, holding what the parts that read give it, so that the
/// fields that name it raise no error of their own; they reach snapfit
/// through whatever `crate` path the arguments give.
fn refused(
    args: &TokenStream,
    item: &syn::ItemStruct,
    errors: &DomainErrors,
    runtime: &syn::Path,
) -> TokenStream {
    let containers = ContainerPaths::of(args, &item.attrs);
    let errors = Origins::new(args, item).compile_errors(errors);
    let others: TokenStream = other_containers(item, &containers)
        .iter()
        .map(|other| errors_of_other(other, item))
        .collect();
    let fallback = fallback_struct(item, &containers);
    let parts = read_readable_parts(item);
    let types = fallback_dispatched_types(&parts.declarations, &parts.extensions, &parts.fields);
    let aliases = emit_fallback_aliases(item, &types, runtime);
    quote!(#errors #others #fallback #aliases)
}
