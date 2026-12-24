use std::fmt::Display;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl Display + '_,

    #[transient(context = &Guest, build = factory)]
    motto: &'static impl Display,

    #[transient(context = &Guest, async = true, build = factory)]
    awaited: impl Display + '_,

    #[transient(context = &Guest, fallible = true, build = factory)]
    checked: impl Display + '_,

    #[transient(context = &Guest, async = true, build = factory)]
    awaited_motto: &'static impl Display,

    #[transient(context = &Guest, fallible = true, build = factory)]
    checked_motto: &'static impl Display,
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Display + '_ {
        &inputs.context.name
    }

    fn build_motto(_inputs: DeskMottoInputs<'_>) -> &'static impl Display {
        &"Welcome"
    }

    async fn build_awaited(inputs: DeskAwaitedInputs<'_>) -> impl Display + '_ {
        &inputs.context.name
    }

    fn build_checked(
        inputs: DeskCheckedInputs<'_>,
    ) -> Result<impl Display + '_, Box<dyn std::error::Error + Send + Sync>> {
        Ok(&inputs.context.name)
    }

    async fn build_awaited_motto(_inputs: DeskAwaitedMottoInputs<'_>) -> &'static impl Display {
        &"Welcome"
    }

    fn build_checked_motto(
        _inputs: DeskCheckedMottoInputs<'_>,
    ) -> Result<&'static impl Display, Box<dyn std::error::Error + Send + Sync>> {
        Ok(&"Welcome")
    }
}
