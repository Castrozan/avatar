use std::io;
use std::process::ExitCode;

use super::RoleCommand;
use crate::tools::{browser, stop, succeed};
use crate::{doctor, start, wake};

pub(super) fn run(command: RoleCommand) -> io::Result<ExitCode> {
    match command {
        RoleCommand::Start(options) => Ok(start::run(&options)),
        RoleCommand::Stop => Ok(stop::run()),
        RoleCommand::Controls => succeed(browser::open_controls()),
        RoleCommand::Listen(options) => Ok(start::listen::run(&options)),
        RoleCommand::Notes(options) => Ok(start::notes::run(&options)),
        RoleCommand::Wake(options) => wake::run(&options),
        RoleCommand::Doctor(options) => doctor::run(&options, None),
    }
}
