use std::io;
use std::process::ExitCode;

use super::RoleCommand;
use crate::mac::{meeting, wake};
use crate::support::configuration::Configuration;
use crate::{doctor, start};

fn verb(name: &str) -> io::Result<ExitCode> {
    meeting::carry_out(&[name.to_owned()])
}

pub(super) fn run(command: RoleCommand, configuration: &Configuration) -> io::Result<ExitCode> {
    let host = configuration.machine.host.as_deref();
    match command {
        RoleCommand::Start(options) => meeting::carry_out(&options.mac_arguments()),
        RoleCommand::Stop => verb("stop"),
        RoleCommand::Controls => verb("controls"),
        RoleCommand::Listen(options) => meeting::listen(options.arguments()),
        RoleCommand::Notes(options) => start::notes::run_on_mac(&options),
        RoleCommand::Wake(options) => wake::run(&options),
        RoleCommand::Doctor(options) => doctor::run(&options, host),
    }
}
