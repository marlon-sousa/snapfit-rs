use snapfit::container;

pub struct Guest;
pub struct CheckIn;
pub struct Receipt;

#[container]
pub struct FrontDesk {
    #[transient(context = &Guest, build = factory, fallible = true)]
    check_in: CheckIn,

    #[transient(deps = [check_in])]
    check_in_provider: Receipt,
}
