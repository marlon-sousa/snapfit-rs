use std::fmt::Display;

use snapfit::container;

pub struct Guest {
    pub name: String,
}

macro_rules! desk {
    ($lifetime:lifetime) => {
        #[container]
        pub struct Desk {
            #[transient(context = &Guest, build = factory)]
            greeting: impl Display + $lifetime,
        }

        impl DeskFactories for Desk {
            fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Display {
                &inputs.context.name
            }
        }
    };
}

desk!('gen);
