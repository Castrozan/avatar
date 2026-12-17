use std::io;
use std::process::ExitCode;

use super::RoleCommand;
use crate::mac::{meeting, wake};
use crate::support::configuration::Configuration;
use crate::{doctor, start};

fn verb(name: &str, configuration: &Configuration) -> io::Result<ExitCode> {
    meeting::carry_out(&[name.to_owned()], configuration)
}

pub(super) fn run(command: RoleCommand, configuration: &Configuration) -> io::Result<ExitCode> {
    let host = configuration.machine.host.as_deref();
    match command {
        RoleCommand::Start(options) => meeting::carry_out(&options.mac_arguments(), configuration),
        RoleCommand::Stop => verb("stop", configuration),
        RoleCommand::Controls => verb("controls", configuration),
        RoleCommand::Listen(options) => meeting::listen(options.arguments(), configuration),
        RoleCommand::Meeting(options) => start::meeting::run_on_mac(&options, configuration),
        RoleCommand::Wake(options) => wake::run(&options, configuration),
        RoleCommand::Doctor(options) => doctor::run(&options, host),
    }
}
