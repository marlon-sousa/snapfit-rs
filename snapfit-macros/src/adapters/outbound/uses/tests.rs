use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::plan_for;
use crate::test_support::pretty;

/// No field allows dead code: the hidden `Stored` impl reads each singleton,
/// raw or underscored names included, and names each transient's getter and
/// provider getter, and a `const` names the container's constructor.
#[test]
fn the_container_reads_every_singleton_and_names_every_getter_and_its_constructor() {
    let plan = plan_for(parse_quote! {
        struct Shop {
            #[singleton]
            _config: Arc<Config>,
            #[singleton]
            r#type: Arc<Kind>,
            #[transient]
            _cache: Cache,
            #[transient(deps = [r#type])]
            r#ref: Reference,
        }
    });

    insta::assert_snapshot!(pretty(emit_uses(&plan)));
}
