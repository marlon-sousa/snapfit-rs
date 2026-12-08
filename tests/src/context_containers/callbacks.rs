//! A greeting desk whose transients take the callback that writes a name:
//! borrowed as a trait object, handed to factories and passed on by a
//! transient built by `new`, or owned in a box whose callback takes any
//! lifetime; a signature whose factory can fail, got by `try_get_` and
//! passed its context by a letter built by `new`; and a toast whose
//! callback binds its own `'a`, plain or raw.

use std::error::Error;
use std::fmt;

use snapfit::container;

pub struct Greeting {
    pub text: String,
}

pub struct Banner {
    pub text: String,
}

pub struct Welcome {
    pub greeting: Greeting,
    pub banner: Banner,
}

impl Welcome {
    pub fn new(greeting: Greeting, banner: Banner) -> Self {
        Self { greeting, banner }
    }
}

pub struct Farewell {
    pub text: String,
}

pub struct Signature {
    pub text: String,
}

pub struct Letter {
    pub signature: Signature,
}

impl Letter {
    pub fn new(signature: Signature) -> Self {
        Self { signature }
    }
}

pub struct Toast {
    pub text: String,
}

#[derive(Debug)]
pub struct EmptyName;

impl fmt::Display for EmptyName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the callback wrote an empty name")
    }
}

impl Error for EmptyName {}

#[container]
pub struct GreetingDesk {
    #[transient(context = &dyn Fn(&str) -> String, build = factory)]
    greeting: Greeting,

    #[transient(context = &dyn Fn(&str) -> String, build = factory)]
    banner: Banner,

    #[transient(deps = [greeting, banner], context = &dyn Fn(&str) -> String)]
    welcome: Welcome,

    #[transient(context = Box<dyn for<'x> Fn(&'x str) -> String>, build = factory)]
    farewell: Farewell,

    #[transient(context = &dyn Fn(&str) -> String, build = factory, fallible = true)]
    signature: Signature,

    #[transient(deps = [signature], context = &dyn Fn(&str) -> String)]
    letter: Letter,

    #[transient(context = &dyn for<'a> Fn(&'a str) -> String, build = factory)]
    toast: Toast,

    #[transient(context = &dyn for<'r#a> Fn(&'r#a str) -> String, build = factory)]
    raw_toast: Toast,
}

impl GreetingDeskFactories for GreetingDesk {
    fn build_greeting(inputs: GreetingDeskGreetingInputs<'_>) -> Greeting {
        Greeting {
            text: format!("Hello, {}!", (inputs.context)("Ada")),
        }
    }

    fn build_banner(inputs: GreetingDeskBannerInputs<'_>) -> Banner {
        Banner {
            text: format!("Welcome aboard, {}", (inputs.context)("Ada")),
        }
    }

    fn build_farewell(inputs: GreetingDeskFarewellInputs) -> Farewell {
        Farewell {
            text: format!("Goodbye, {}.", (inputs.context)("Ada")),
        }
    }

    fn build_toast(inputs: GreetingDeskToastInputs<'_>) -> Toast {
        Toast {
            text: format!("To {}!", (inputs.context)("Ada")),
        }
    }

    fn build_raw_toast(inputs: GreetingDeskRawToastInputs<'_>) -> Toast {
        Toast {
            text: format!("Cheers, {}!", (inputs.context)("Ada")),
        }
    }

    fn build_signature(
        inputs: GreetingDeskSignatureInputs<'_>,
    ) -> Result<Signature, Box<dyn Error + Send + Sync>> {
        let name = (inputs.context)("Ada");
        if name.is_empty() {
            return Err(Box::new(EmptyName));
        }
        Ok(Signature { text: name })
    }
}
