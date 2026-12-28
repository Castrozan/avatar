use std::io;
use std::process::ExitCode;

use super::RoleCommand;
use crate::mac::{meeting, wake};
use crate::start::StartOptions;
use crate::support::configuration::Configuration;
use crate::{doctor, start};

fn verb(name: &str, configuration: &Configuration) -> io::Result<ExitCode> {
    meeting::carry_out(&[name.to_owned()], configuration)
}

fn start(options: &StartOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    let virtual_only = options.virtual_only.then_some("--virtual-only");
    let arguments = std::iter::once("start").chain(virtual_only);
    let arguments: Vec<String> = arguments.map(str::to_owned).collect();
    meeting::carry_out(&arguments, configuration)
}

pub(super) fn run(command: RoleCommand, configuration: &Configuration) -> io::Result<ExitCode> {
    match command {
        RoleCommand::Start(options) => start(&options, configuration),
        RoleCommand::Stop => verb("stop", configuration),
        RoleCommand::Controls => verb("controls", configuration),
        RoleCommand::Listen(options) => meeting::listen(options.arguments(), configuration),
        RoleCommand::Meeting(options) => start::meeting::run_on_mac(&options, configuration),
        RoleCommand::Wake(options) => wake::run(&options, configuration),
        RoleCommand::Doctor(options) => doctor::run_on_mac(&options, configuration),
    }
}
