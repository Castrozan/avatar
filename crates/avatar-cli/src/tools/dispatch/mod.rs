use std::io;
use std::process::ExitCode;

use avatar_control::command::{CommandEndpoints, random_identifier, run_command};
use clap::Args;
use tokio::runtime::Builder;

use super::hosts::claim_floor::claim_floor_for_speaking;
use crate::support::configuration::{Configuration, Role};

#[cfg(test)]
mod tests;

const SPEAK: &str = "speak";

#[derive(Args)]
pub(crate) struct DispatchOptions {
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "status | mode | character | expression | gesture | pose | look | capabilities | idle | presence | stop-speaking | speak, then their arguments"
    )]
    arguments: Vec<String>,
}

impl DispatchOptions {
    fn speaks(&self) -> bool {
        self.arguments.first().is_some_and(|word| word == SPEAK)
    }
}

pub(crate) fn run(
    options: &DispatchOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let endpoints = configuration.command_endpoints();
    claim_then_dispatch(
        options,
        configuration.machine.role,
        || claim_floor_for_speaking(configuration),
        |arguments| dispatch(arguments, &endpoints),
    )
}

fn claim_then_dispatch(
    options: &DispatchOptions,
    role: Role,
    claim_floor: impl FnOnce() -> io::Result<bool>,
    dispatch: impl FnOnce(&[String]) -> io::Result<ExitCode>,
) -> io::Result<ExitCode> {
    if role == Role::Host && options.speaks() && !claim_floor()? {
        return Ok(ExitCode::FAILURE);
    }
    dispatch(&options.arguments)
}

fn dispatch(arguments: &[String], endpoints: &CommandEndpoints) -> io::Result<ExitCode> {
    let identifier = random_identifier()?;
    let code = Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(exchange(arguments, endpoints, &identifier));
    Ok(u8::try_from(code).map_or(ExitCode::FAILURE, ExitCode::from))
}

async fn exchange(arguments: &[String], endpoints: &CommandEndpoints, identifier: &str) -> i32 {
    let (mut stdout, mut stderr) = (io::stdout().lock(), io::stderr().lock());
    run_command(arguments, endpoints, identifier, &mut stdout, &mut stderr).await
}
