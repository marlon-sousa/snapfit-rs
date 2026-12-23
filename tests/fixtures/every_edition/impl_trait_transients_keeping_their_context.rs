//! Transients whose type holds an `impl Trait` and whose value keeps the
//! borrowed context a factory is given: alone, inside another type, behind a
//! reference, awaited, failing, deprecated, under an allow, joined with others
//! in a future that is `Send`, and passed through a macro whole or in pieces.
#![warn(missing_docs, impl_trait_overcaptures, impl_trait_redundant_captures)]

use std::fmt::Display;
use std::future::Future;
use std::sync::Arc;

use snapfit::container;

/// The guest a value is made for.
pub struct Guest {
    /// The guest's name.
    pub name: String,
}

/// Why a badge is not made.
#[derive(Debug)]
pub struct Unnamed;

impl Display for Unnamed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the guest has no name")
    }
}

impl std::error::Error for Unnamed {}

/// What a desk wraps its values in.
pub trait Wrapping {
    /// The wrapped value.
    type Wrapped<T>;
}

impl Wrapping for Desk {
    type Wrapped<T> = Option<T>;
}

macro_rules! lobby {
    ($plate:ty) => {
        /// A lobby whose transient's type comes through a macro.
        #[container]
        pub struct Lobby {
            #[transient(context = &Guest, build = factory)]
            plate: $plate,
        }
    };
}

lobby!(impl Display);

impl LobbyFactories for Lobby {
    fn build_plate(inputs: LobbyPlateInputs<'_>) -> impl Display {
        &inputs.context.name
    }
}

macro_rules! hall {
    ($trait:path, $name:ident, $output:ty, $($rest:tt)*) => {
        /// A hall whose transients' types come through a macro in pieces.
        #[container]
        pub struct Hall {
            #[transient(context = &Guest, build = factory)]
            by_path: impl $trait,

            #[transient(context = &Guest, build = factory)]
            by_name: impl $name,

            #[transient(context = &Guest, build = factory)]
            by_output: impl Fn(&str) -> $output,

            #[transient(context = &Guest, build = factory)]
            by_tokens: $($rest)*,
        }
    };
}

hall!(std::fmt::Display, Display, String, impl Display + Send);

impl HallFactories for Hall {
    fn build_by_path(inputs: HallByPathInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_by_name(inputs: HallByNameInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_by_output(inputs: HallByOutputInputs<'_>) -> impl Fn(&str) -> String {
        move |word| format!("{word}, {}", inputs.context.name)
    }

    fn build_by_tokens(inputs: HallByTokensInputs<'_>) -> impl Display + Send {
        &inputs.context.name
    }
}

/// A deprecated desk with a deprecated transient.
#[deprecated]
#[container]
pub struct OldDesk {
    #[deprecated]
    #[transient(context = &Guest, build = factory)]
    greeting: impl Display,
}

#[allow(deprecated)]
impl OldDeskFactories for OldDesk {
    fn build_greeting(inputs: OldDeskGreetingInputs<'_>) -> impl Display {
        &inputs.context.name
    }
}

/// A desk that allows a lint, as its transient does.
#[container]
#[allow(deprecated)]
pub struct LenientDesk {
    #[transient(context = &Guest, build = factory)]
    #[allow(deprecated)]
    greeting: impl Display,
}

impl LenientDeskFactories for LenientDesk {
    fn build_greeting(inputs: LenientDeskGreetingInputs<'_>) -> impl Display {
        &inputs.context.name
    }
}

/// The desk.
#[container]
pub struct Desk {
    #[transient(context = &Guest, build = factory)]
    greeting: impl Display,

    #[transient(context = &'_ Guest, build = factory)]
    letters: impl Iterator<Item = impl Display>,

    #[transient(context = &Guest, build = factory)]
    maybe: Option<impl Display + Send>,

    #[transient(context = &Guest, build = factory)]
    unsized_box: Box<impl Display + ?Sized>,

    #[transient(context = &Guest, build = factory)]
    wrapped: <Desk as Wrapping>::Wrapped<impl Display>,

    #[transient(context = &Guest, build = factory)]
    motto: &'static (impl Display + 'static),

    #[transient(context = &Guest, build = factory)]
    pair: (impl Display, impl Display),

    #[transient(context = &Guest, build = factory)]
    #[rustfmt::skip]
    signed: impl Display +,

    #[transient(context = &Guest, build = factory)]
    boxed: Box<impl Display>,

    #[transient(context = &Guest, build = factory)]
    row: [impl Display; 1],

    #[transient(context = &Guest, build = factory)]
    reader: impl AsyncFn(&str) -> usize,

    #[transient(context = &Guest, build = factory)]
    writer: impl for<'a> Fn(&'a str) -> String,

    #[transient(context = &Guest, build = factory, fallible = true)]
    pass: impl Display,

    #[transient(context = &Guest, build = factory, fallible = true, error = Unnamed)]
    badge: impl Display,
}

impl DeskFactories for Desk {
    fn build_greeting(inputs: DeskGreetingInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_letters(inputs: DeskLettersInputs<'_>) -> impl Iterator<Item = impl Display> {
        inputs.context.name.split(' ')
    }

    fn build_maybe(inputs: DeskMaybeInputs<'_>) -> Option<impl Display + Send> {
        Some(&inputs.context.name)
    }

    fn build_unsized_box(inputs: DeskUnsizedBoxInputs<'_>) -> Box<impl Display + ?Sized> {
        Box::new(&inputs.context.name)
    }

    fn build_wrapped(
        inputs: DeskWrappedInputs<'_>,
    ) -> <Desk as Wrapping>::Wrapped<impl Display> {
        Some(&inputs.context.name)
    }

    fn build_motto(_inputs: DeskMottoInputs<'_>) -> &'static (impl Display + 'static) {
        &"Welcome"
    }

    fn build_pair(inputs: DeskPairInputs<'_>) -> (impl Display, impl Display) {
        (&inputs.context.name, &inputs.context.name)
    }

    fn build_signed(inputs: DeskSignedInputs<'_>) -> impl Display {
        &inputs.context.name
    }

    fn build_boxed(inputs: DeskBoxedInputs<'_>) -> Box<impl Display> {
        Box::new(&inputs.context.name)
    }

    fn build_row(inputs: DeskRowInputs<'_>) -> [impl Display; 1] {
        [&inputs.context.name]
    }

    fn build_reader(inputs: DeskReaderInputs<'_>) -> impl AsyncFn(&str) -> usize {
        async move |word: &str| word.len() + inputs.context.name.len()
    }

    fn build_writer(inputs: DeskWriterInputs<'_>) -> impl for<'a> Fn(&'a str) -> String {
        move |word| format!("{word}, {}", inputs.context.name)
    }

    fn build_pass(
        inputs: DeskPassInputs<'_>,
    ) -> Result<impl Display, Box<dyn std::error::Error + Send + Sync>> {
        Ok(&inputs.context.name)
    }

    fn build_badge(inputs: DeskBadgeInputs<'_>) -> Result<impl Display, Unnamed> {
        inputs.context.name.split(' ').next().ok_or(Unnamed)
    }
}

/// The settings of the async desk.
#[derive(Default)]
pub struct Config;

/// The desk whose values are awaited.
#[container(concurrent_build = true)]
pub struct AsyncDesk {
    #[singleton(build = default)]
    config: Arc<Config>,

    #[transient(context = &Guest, build = factory, async = true)]
    greeting: impl Display + Send,

    #[transient(deps = [config], context = &Guest, build = factory, async = true, fallible = true)]
    pass: impl Display + Send,
}

impl AsyncDeskFactories for AsyncDesk {
    async fn build_greeting(inputs: AsyncDeskGreetingInputs<'_>) -> impl Display + Send {
        &inputs.context.name
    }

    async fn build_pass(
        inputs: AsyncDeskPassInputs<'_>,
    ) -> Result<impl Display + Send, Box<dyn std::error::Error + Send + Sync>> {
        Ok(&inputs.context.name)
    }
}

/// Everything the desk makes for one guest, read while the guest lives.
pub fn made_for(desk: &Desk, guest: &Guest) -> String {
    let provider = desk.get_greeting_provider();
    let letters: Vec<String> = desk.get_letters(guest).map(|word| word.to_string()).collect();
    let shown = [
        desk.get_greeting(guest).to_string(),
        provider.get(guest).to_string(),
        desk.get_motto(guest).to_string(),
        (desk.get_writer(guest))("Hello"),
        letters.join(" "),
    ];
    let maybe = desk.get_maybe(guest).map(|value| value.to_string());
    let pass = desk.try_get_pass(guest).map(|value| value.to_string());
    let badge = desk.try_get_badge(guest).map(|value| value.to_string());
    format!("{shown:?} {maybe:?} {pass:?} {badge:?}")
}

/// Everything the async desk makes for one guest.
pub async fn awaited_for(desk: &AsyncDesk, guest: &Guest) -> String {
    let greeting = desk.get_greeting(guest).await.to_string();
    let pass = desk.try_get_pass(guest).await.map(|value| value.to_string());
    format!("{greeting} {pass:?}")
}

/// The async desk's values, awaited in a future another thread may run.
pub fn awaited_anywhere<'a>(
    desk: &'a AsyncDesk,
    guest: &'a Guest,
) -> impl Future<Output = String> + Send + 'a {
    awaited_for(desk, guest)
}

/// A trait in parentheses of the user's own.
#[allow(unused_parens)]
pub mod enclosed {
    use std::fmt::Display;

    use snapfit::container;

    use super::Guest;

    /// The porch.
    #[container]
    pub struct Porch {
        #[transient(context = &Guest, build = factory)]
        only: impl (Display),

        #[transient(context = &Guest, build = factory)]
        first: impl (Display) + Send,
    }

    impl PorchFactories for Porch {
        fn build_only(inputs: PorchOnlyInputs<'_>) -> impl Display {
            &inputs.context.name
        }

        fn build_first(inputs: PorchFirstInputs<'_>) -> impl Display + Send {
            &inputs.context.name
        }
    }
}
