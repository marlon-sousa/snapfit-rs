//! An async factory that borrows its caller's context across its await,
//! and awaits a provider it receives.

use snapfit::container;

pub struct ServerChoice {
    pub server: String,
}

pub struct Line {
    pub port: u16,
}

pub struct Call {
    pub server: String,
    pub port: u16,
}

async fn dial(port: u16) -> Line {
    Line { port }
}

#[container]
pub struct Switchboard {
    #[transient(context = u16, async = true, build = factory)]
    line: Line,

    #[transient(deps = [line], context = &ServerChoice, async = true, build = factory)]
    call: Call,
}

impl SwitchboardFactories for Switchboard {
    async fn build_line(inputs: SwitchboardLineInputs) -> Line {
        dial(inputs.context).await
    }

    async fn build_call(inputs: SwitchboardCallInputs<'_>) -> Call {
        let line = inputs.line.get(443).await;
        Call {
            server: inputs.context.server.clone(),
            port: line.port,
        }
    }
}
