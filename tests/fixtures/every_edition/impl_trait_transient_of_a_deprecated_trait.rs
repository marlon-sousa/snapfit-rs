use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[deprecated]
pub trait Shown {}

#[allow(deprecated)]
impl Shown for &String {}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl Shown,
}

#[allow(deprecated)]
impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Shown {
        &inputs.context.name
    }
}
