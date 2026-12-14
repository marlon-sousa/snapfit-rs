use rstest::rstest;
use syn::parse_quote;

use super::assignment::assignment_checked;
use super::built;
use crate::adapters::outbound::expr::ValueSource;

#[rstest]
#[case::plain("plain", "<DiskReader>::new()", "DiskReader")]
#[case::opened(
    "opened",
    "<DiskReader>::open(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config))",
    "DiskReader"
)]
#[case::built(
    "built",
    "(<Cache<Order>>::builder()).config(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).build()",
    "Cache<Order>"
)]
fn an_arc_of_a_trait_object_is_built_by_the_implementation_it_names_checked_then_wrapped(
    #[case] field: &str,
    #[case] call: &str,
    #[case] implementation: &str,
) {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[singleton]
            config: Arc<Config>,
            #[singleton(implementation = DiskReader)]
            plain: Arc<dyn Reader>,
            #[singleton(deps = [config], implementation = DiskReader, build = constructor(open))]
            opened: Arc<dyn Reader + Send + Sync>,
            #[singleton(deps = [config], implementation = Cache<Order>, build = builder)]
            built: Arc<dyn Reader>,
        }
    };

    assert_eq!(
        built(item, field, ValueSource::Locals),
        format!(
            "{{let__snapfit_implementation=::std::sync::Arc::new({});__snapfit_implementation}}",
            assignment_checked(call, implementation)
        )
    );
}
