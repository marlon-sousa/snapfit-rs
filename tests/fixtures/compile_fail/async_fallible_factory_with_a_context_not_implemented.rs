use snapfit::container;

pub struct Call;

#[container(field_defaults(async = true, fallible = true))]
pub struct Switchboard {
    #[transient(context = &str, error = std::io::Error, build = factory)]
    call: Call,
}
