use snapfit::container;

pub struct Handler;

#[container]
pub struct App {
    #[transient(deps = [missing])]
    handler: Handler,
}
