use syn::parse_quote;

use super::*;
use crate::adapters::outbound::test_support::{plan_for, step};
use crate::domain::FreshValues;
use crate::test_support::compact;

mod asynchronous;
mod checked;
mod dispatched;
mod fallible;
mod implementation;

/// `built`, the code that builds `field` of `App`, wrapped into a `BuildError`.
fn wrapped(built: &str, field: &str) -> String {
    format!(
        "match{{let__snapfit_built={built};::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"App\",\"{field}\")}}{{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}}}"
    )
}

/// `value`, checked by a `let` to be `ty`, as a function that is no
/// `async fn` checks the value of a field that names its `implementation`.
fn let_checked(value: &str, ty: &str) -> String {
    format!(
        "{{let__snapfit_unchecked={value};{{let__snapfit_checked:{ty}=__snapfit_unchecked;__snapfit_checked}}}}"
    )
}

fn built(item: syn::ItemStruct, name: &str, source: ValueSource) -> String {
    let plan = plan_for(item);
    compact(construct(
        step(&plan, name),
        Site {
            container: plan.syntax,
            source,
            errors: ErrorTarget::Boxed,
            fresh: FreshValues::OneAfterAnother,
            body: Execution::Sync,
        },
    ))
}

#[test]
fn a_generic_or_qualified_type_is_constructed_through_a_qualified_path() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[singleton]
            names: Vec<String>,
            #[singleton]
            config: ::std::sync::Arc<Config>,
            #[singleton]
            counter: Counter,
            #[singleton(deps = [counter])]
            shared: Arc<Mutex<Counter>>,
        }
    };

    assert_eq!(
        built(item.clone(), "names", ValueSource::Locals),
        "<Vec<String>>::new()"
    );
    assert_eq!(
        built(item.clone(), "config", ValueSource::Locals),
        "::std::sync::Arc::new(<Config>::new())"
    );
    assert_eq!(
        built(item, "shared", ValueSource::Locals),
        "::std::sync::Arc::new(<Mutex<Counter>>::new(<Counteras::std::clone::Clone>::clone(&__snapfit_counter)))"
    );
}

#[test]
fn a_nested_transient_is_received_bound_to_its_type_and_a_singleton_gets_its_provider() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[singleton]
            config: Arc<Config>,
            #[singleton(deps = [checkout, config])]
            orders: Arc<Orders>,
            #[transient(deps = [pricing])]
            checkout: Checkout,
            #[transient(deps = [config])]
            pricing: Pricing,
        }
    };

    assert_eq!(
        built(item.clone(), "orders", ValueSource::Locals),
        "::std::sync::Arc::new(<Orders>::new(AppCheckoutProvider{config:<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)},<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)))"
    );
    assert_eq!(
        built(item, "checkout", ValueSource::ContainerFields),
        "{let__snapfit_transient:Checkout={let__snapfit_received_0={let__snapfit_transient:Pricing={let__snapfit_received_0=<Arc<Config>as::std::clone::Clone>::clone(&self.config);{let__snapfit_unchecked=<Pricing>::new(__snapfit_received_0);(||->Pricing{__snapfit_unchecked})()}};__snapfit_transient};{let__snapfit_unchecked=<Checkout>::new(__snapfit_received_0);(||->Checkout{__snapfit_unchecked})()}};__snapfit_transient}"
    );
}

#[test]
fn a_factory_is_called_through_its_trait_with_its_inputs_by_name() {
    let item: syn::ItemStruct = parse_quote! {
        struct Shop {
            #[singleton]
            read_db: Arc<Database>,
            #[transient]
            clock: Clock,
            #[singleton(deps = [clock, read_db], build = factory)]
            orders: Arc<dyn OrderStore>,
        }
    };

    assert_eq!(
        built(item.clone(), "orders", ValueSource::Locals),
        "<ShopasShopFactories>::build_orders(ShopOrdersInputs{clock:ShopClockProvider{},read_db:<Arc<Database>as::std::clone::Clone>::clone(&__snapfit_read_db)})"
    );
    assert_eq!(
        built(item, "orders", ValueSource::ContainerFields),
        "<ShopasShopFactories>::build_orders(ShopOrdersInputs{clock:ShopClockProvider{},read_db:<Arc<Database>as::std::clone::Clone>::clone(&self.read_db)})"
    );
}

#[test]
fn a_transient_built_by_its_factory_is_left_unbound_since_the_trait_types_it() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[transient(build = factory)]
            ranking: impl Ranking,
            #[transient(deps = [ranking])]
            search: Search,
        }
    };

    assert_eq!(
        built(item, "search", ValueSource::ContainerFields),
        "{let__snapfit_transient:Search={let__snapfit_received_0=<AppasAppFactories>::build_ranking(AppRankingInputs{});{let__snapfit_unchecked=<Search>::new(__snapfit_received_0);(||->Search{__snapfit_unchecked})()}};__snapfit_transient}"
    );
}

#[test]
fn a_transient_whose_type_holds_a_type_macro_is_left_unbound_since_each_copy_expands_it() {
    let item: syn::ItemStruct = parse_quote! {
        struct App {
            #[transient]
            session: session_type!(),
            #[transient(deps = [session])]
            cart: Vec<cart_type!()>,
        }
    };

    assert_eq!(
        built(item, "cart", ValueSource::ContainerFields),
        "{let__snapfit_received_0=<session_type!()>::new();<Vec<cart_type!()>>::new(__snapfit_received_0)}"
    );
}

#[test]
fn default_calls_the_default_trait_and_wraps_an_arc() {
    let item: syn::ItemStruct = parse_quote! {
        struct Shop {
            #[singleton(build = default)]
            rates: Arc<TaxRates>,
            #[singleton(build = default)]
            clock: Clock,
        }
    };

    assert_eq!(
        built(item.clone(), "rates", ValueSource::Locals),
        "::std::sync::Arc::new(<TaxRatesas::std::default::Default>::default())"
    );
    assert_eq!(
        built(item, "clock", ValueSource::Locals),
        "<Clockas::std::default::Default>::default()"
    );
}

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
        "::std::sync::Arc::new((<SiteWriter>::builder()).memory(<Arc<MemoryFiles>as::std::clone::Clone>::clone(&__snapfit_memory_files)).disk(<Arc<FolderFiles>as::std::clone::Clone>::clone(&__snapfit_folder_files)).build())"
    );
    assert_eq!(
        built(item, "reader", ValueSource::ContainerFields),
        "(<Reader>::make()).folder_files(<Arc<FolderFiles>as::std::clone::Clone>::clone(&self.folder_files)).done()"
    );
}
