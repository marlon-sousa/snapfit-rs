//! Names that were free before edition 2024 reserved them.
#![allow(non_camel_case_types)]

use snapfit::container;

pub struct Guest {
    pub name: String,
}

pub mod words {
    pub trait gen {}

    impl gen for &String {}
}

pub trait gen {
    fn word(&self) -> &str;
}

impl gen for &String {
    fn word(&self) -> &str {
        self
    }
}

#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl gen,

    #[transient(context = &Guest, build = factory)]
    by_path: impl words::gen + Send,

    #[transient(context = &Guest, build = factory)]
    raw: impl words::r#gen,

    #[transient(context = &Guest, build = factory)]
    echo: impl for<'gen> Fn(&'gen str) -> &'gen str,
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl gen {
        &inputs.context.name
    }

    fn build_by_path(inputs: DeskByPathInputs<'_>) -> impl words::gen + Send {
        &inputs.context.name
    }

    fn build_raw(inputs: DeskRawInputs<'_>) -> impl words::gen {
        &inputs.context.name
    }

    fn build_echo(inputs: DeskEchoInputs<'_>) -> impl for<'gen> Fn(&'gen str) -> &'gen str {
        move |word| {
            assert_ne!(word, inputs.context.name);
            word
        }
    }
}
