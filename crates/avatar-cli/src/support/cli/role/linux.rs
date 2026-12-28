use std::io;
use std::process::ExitCode;

use super::RoleCommand;
use crate::support::configuration::Configuration;
use crate::tools::{browser, stop, succeed};
use crate::{doctor, start, wake};

pub(super) fn run(command: RoleCommand, configuration: &Configuration) -> io::Result<ExitCode> {
    match command {
        RoleCommand::Start(options) => Ok(start::run(&options, configuration)),
        RoleCommand::Stop => Ok(stop::run()),
        RoleCommand::Controls => succeed(browser::open_controls()),
        RoleCommand::Listen(options) => Ok(start::listen::run(&options)),
        RoleCommand::Meeting(options) => Ok(start::meeting::run(&options, configuration)),
        RoleCommand::Wake(options) => wake::run(&options, configuration),
        RoleCommand::Doctor(options) => doctor::run_on_host(&options, configuration),
    }
}
