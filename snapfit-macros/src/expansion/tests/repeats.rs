//! Tests: a setting written again is refused beside the container's other
//! problems, instead of hiding them.

use proc_macro2::TokenStream;
use quote::quote;
use rstest::rstest;

use super::{compile_errors, container_attribute};

const UNKNOWN: &str = "unknown dependency 'confog' on field 'db'";

/// A container whose field `db` names a dependency it does not declare,
/// with `args` and `config`'s attribute settings as written.
fn errors(args: TokenStream, config: TokenStream) -> Vec<String> {
    compile_errors(&container_attribute(
        args,
        quote! {
            pub struct App {
                #[singleton(#config)]
                config: Arc<Config>,
                #[singleton(deps = [confog])]
                db: Arc<Database>,
            }
        },
    ))
}

#[rstest]
#[case::crate_in_the_arguments(quote!(crate = snapfit, crate = snapfit), quote!(), "crate")]
#[case::concurrent_build_in_the_arguments(
    quote!(concurrent_build = false, concurrent_build = false),
    quote!(),
    "concurrent_build"
)]
#[case::field_defaults_in_the_arguments(
    quote!(field_defaults(fallible = false), field_defaults(fallible = false)),
    quote!(),
    "field_defaults"
)]
#[case::a_setting_inside_field_defaults(
    quote!(field_defaults(fallible = false, fallible = false)),
    quote!(),
    "fallible"
)]
#[case::build_on_a_field(quote!(), quote!(build = default, build = default), "build")]
#[case::fallible_on_a_field(quote!(), quote!(fallible = false, fallible = false), "fallible")]
#[case::async_on_a_field(quote!(), quote!(async = false, async = false), "async")]
#[case::deps_on_a_field(quote!(), quote!(deps = [], deps = []), "deps")]
fn a_setting_written_again_is_refused_beside_the_container_s_other_problems(
    #[case] args: TokenStream,
    #[case] config: TokenStream,
    #[case] setting: &str,
) {
    let errors = errors(args, config);

    let repeated = format!("the setting '{setting}' is written more than once; keep one");
    assert!(
        errors.iter().any(|error| error.ends_with(&repeated)),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|error| error.starts_with(UNKNOWN)),
        "{errors:?}"
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}

#[test]
fn a_copy_s_own_problem_is_refused_beside_the_container_s_other_problems() {
    let errors = errors(quote!(), quote!(build = default, build = sideways));

    assert!(
        errors
            .iter()
            .any(|error| error.starts_with("build = sideways")),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|error| error.starts_with(UNKNOWN)),
        "{errors:?}"
    );
    assert_eq!(errors.len(), 3, "{errors:?}");
}

#[rstest]
#[case::implementation(
    quote!(#[singleton(implementation = Disk, implementation = Disk)] store: Arc<dyn Store>),
    "implementation is given more than once",
    2
)]
#[case::implementations(
    quote!(#[singleton(build = factory, implementations = [Disk], implementations = [Disk])] store: Arc<dyn Store>),
    "implementations is given more than once",
    // A field of no dispatched type is also refused for naming implementations.
    3
)]
#[case::context(
    quote!(#[transient(context = &Request, context = &Request)] report: Report),
    "context is given more than once",
    2
)]
#[case::error(
    quote!(#[transient(fallible = true, error = Failed, error = Failed)] report: Report),
    "error is given more than once",
    2
)]
fn a_type_setting_written_again_is_refused_beside_the_container_s_other_problems(
    #[case] field: TokenStream,
    #[case] repeated: &str,
    #[case] count: usize,
) {
    let errors = compile_errors(&container_attribute(
        quote!(),
        quote! {
            pub struct App {
                #field,
                #[singleton(deps = [confog])]
                db: Arc<Database>,
            }
        },
    ));

    assert!(
        errors.iter().any(|error| error.contains(repeated)),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|error| error.starts_with(UNKNOWN)),
        "{errors:?}"
    );
    assert_eq!(errors.len(), count, "{errors:?}");
}

mod mistakes;
