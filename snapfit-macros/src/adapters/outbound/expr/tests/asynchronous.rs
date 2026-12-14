//! Every way of building an async singleton awaits its call, before the
//! value is wrapped in its variant or its `Arc`.

use rstest::rstest;
use syn::parse_quote;

use super::assignment::assignment_checked;
use super::built;
use crate::adapters::outbound::expr::ValueSource;

fn office() -> syn::ItemStruct {
    parse_quote! {
        #[static_dispatch_for(Mailer as Mailers)]
        struct Office {
            #[singleton]
            config: Arc<Config>,
            #[singleton(async = true)]
            clock: Arc<Clock>,
            #[singleton(deps = [config], async = true, build = constructor(connect))]
            db: Arc<Database>,
            #[singleton(async = true)]
            plain: Clock,
            #[singleton(async = true, implementation = RemoteVault)]
            vault: Arc<dyn Vault>,
            #[singleton(async = true, implementation = SmtpMailer)]
            mailer: Mailers,
            #[singleton(deps = [config], async = true, implementation = SmtpMailer, build = constructor(open))]
            shared_mailer: Arc<Mailers>,
            #[singleton(deps = [config], async = true, build = factory)]
            pantry: Arc<Pantry>,
            #[singleton(deps = [config], async = true, build = builder)]
            oven: Arc<Oven>,
            #[singleton(deps = [origin = config], async = true, build = builder(start = plan, finish = dispatch))]
            delivery: Delivery,
            #[singleton(async = true, implementation = RemoteVault, build = builder)]
            remote: Arc<dyn Vault>,
            #[singleton(async = true, build = factory, implementations = [SmtpMailer])]
            outbox: Mailers,
            #[singleton(async = true, fallible = true, build = builder)]
            stove: Arc<Stove>,
        }
    }
}

#[rstest]
#[case::by_new(
    "clock",
    format!("::std::sync::Arc::new({})", assignment_checked("<Clock>::new().await", "Clock"))
)]
#[case::by_a_constructor(
    "db",
    format!(
        "::std::sync::Arc::new({})",
        assignment_checked(
            "<Database>::connect(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).await",
            "Database"
        )
    )
)]
#[case::held_as_a_value("plain", assignment_checked("<Clock>::new().await", "Clock"))]
#[case::by_its_implementation(
    "vault",
    format!(
        "{{let__snapfit_implementation=::std::sync::Arc::new({});__snapfit_implementation}}",
        assignment_checked("<RemoteVault>::new().await", "RemoteVault")
    )
)]
#[case::by_a_dispatched_implementation(
    "mailer",
    format!(
        "<Mailers>::of({})",
        assignment_checked("<SmtpMailer>::new().await", "SmtpMailer")
    )
)]
#[case::by_a_dispatched_implementation_in_an_arc(
    "shared_mailer",
    format!(
        "::std::sync::Arc::new(<Mailers>::of({}))",
        assignment_checked(
            "<SmtpMailer>::open(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).await",
            "SmtpMailer"
        )
    )
)]
#[case::by_a_factory(
    "pantry",
    "<OfficeasOfficeFactories>::build_pantry(OfficePantryInputs{config:<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)}).await"
        .to_owned()
)]
#[case::by_a_builder_awaiting_its_finish_alone(
    "oven",
    format!(
        "::std::sync::Arc::new({})",
        assignment_checked(
            "(<Oven>::builder()).config(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).build().await",
            "Oven"
        )
    )
)]
#[case::by_a_builder_awaiting_its_named_finish_alone(
    "delivery",
    assignment_checked(
        "(<Delivery>::plan()).origin(<Arc<Config>as::std::clone::Clone>::clone(&__snapfit_config)).dispatch().await",
        "Delivery"
    )
)]
#[case::by_its_implementation_s_builder(
    "remote",
    format!(
        "{{let__snapfit_implementation=::std::sync::Arc::new({});__snapfit_implementation}}",
        assignment_checked("(<RemoteVault>::builder()).build().await", "RemoteVault")
    )
)]
#[case::by_a_factory_of_a_dispatched_type(
    "outbox",
    "<OfficeasOfficeFactories>::build_outbox(OfficeOutboxInputs{}).await".to_owned()
)]
#[case::by_a_fallible_builder_awaiting_its_finish_before_its_result_is_checked(
    "stove",
    format!(
        "::std::sync::Arc::new({})",
        assignment_checked(
            "match{let__snapfit_built=(<Stove>::builder()).build().await;::snapfit::__private::BuildResult::into_build_result(__snapfit_built,\"Office\",\"stove\")}{::std::result::Result::Ok(__snapfit_value)=>__snapfit_value,::std::result::Result::Err(__snapfit_error)=>{return::std::result::Result::Err(::std::convert::From::from(__snapfit_error))}}",
            "Stove"
        )
    )
)]
fn an_async_singleton_awaits_what_builds_it_before_wrapping_it(
    #[case] field: &str,
    #[case] expected: String,
) {
    assert_eq!(built(office(), field, ValueSource::Locals), expected);
}
