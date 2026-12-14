//! Tests: a field built by a builder, its dependencies passed to its setters.

use syn::parse_quote;

use super::built;
use super::expected::assignment_checked;
use crate::adapters::outbound::expr::ValueSource;

#[test]
fn a_builder_passes_each_dependency_to_its_setter_and_finishes_the_chain() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[singleton]
            folder_files: Arc<FolderFiles>,
            #[singleton]
            memory_files: Arc<MemoryFiles>,
            #[singleton(deps = [memory = memory_files, disk = folder_files], build = builder)]
            writer: Arc<SiteWriter>,
            #[singleton(deps = [folder_files], build = builder(start = make, finish = done))]
            reader: Reader,
        }
    };

    assert_eq!(
        built(item.clone(), "writer", ValueSource::Locals),
        format!(
            "::std::sync::Arc::new({})",
            assignment_checked(
                "(<SiteWriter>::builder()).memory(<Arc<MemoryFiles>as::std::clone::Clone>::clone(&__snapfit_memory_files)).disk(<Arc<FolderFiles>as::std::clone::Clone>::clone(&__snapfit_folder_files)).build()",
                "SiteWriter"
            )
        )
    );
    assert_eq!(
        built(item, "reader", ValueSource::ContainerFields),
        assignment_checked(
            "(<Reader>::make()).folder_files(<Arc<FolderFiles>as::std::clone::Clone>::clone(&self.folder_files)).done()",
            "Reader"
        )
    );
}
