use std::fmt::Display;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

macro_rules! shown {
    () => {
        impl Display
    };
}

macro_rules! lasting {
    () => {
        impl Display + 'static
    };
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: shown!(),

    #[transient(context = &Guest, build = factory)]
    motto: lasting!(),

    #[transient(context = &Guest, async = true, build = factory)]
    awaited: shown!(),

    #[transient(context = &Guest, fallible = true, build = factory)]
    checked: shown!(),
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_motto(inputs: DeskMottoInputs<'_>) -> impl Display + 'static {
        inputs.context.name.clone()
    }

    async fn build_awaited(inputs: DeskAwaitedInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_checked(
        inputs: DeskCheckedInputs<'_>,
    ) -> Result<impl Display, Box<dyn std::error::Error + Send + Sync>> {
        Ok(&inputs.context.name)
    }
}
