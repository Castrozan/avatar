use std::io::{self, Write};
use std::process::ExitCode;

use avatar_mac::meeting::{ListenCommand, listen_command, listen_to_the_call};
use avatar_mac::talk::HostTalk;

use super::finish;
use crate::mac::room::{code_of, room};
use crate::mac::talk::host;
use crate::start::listen::run_arguments;
use crate::support::configuration::Configuration;

const LISTEN_USAGE: &str = "usage: avatar listen start [-h] [--language LANGUAGE]";

fn start_listening(language: Option<&str>, configuration: &Configuration) -> io::Result<ExitCode> {
    let mut room = room(configuration)?;
    let outcome = listen_to_the_call(&mut room, language).map(|()| 0);
    Ok(finish(&mut room, outcome))
}

fn leave_with(code: i32) -> ExitCode {
    let _ = match code {
        0 => writeln!(io::stdout(), "{LISTEN_USAGE}"),
        _ => writeln!(io::stderr(), "{LISTEN_USAGE}"),
    };
    code_of(code)
}

fn listen_at_host(arguments: &[String], configuration: &Configuration) -> io::Result<ExitCode> {
    let command = [&["listen".to_owned()], arguments].concat();
    let code = host(configuration)?.carry_out_at_host(&command);
    Ok(finish(&mut room(configuration)?, code))
}

pub(crate) fn listen(arguments: &[String], configuration: &Configuration) -> io::Result<ExitCode> {
    match listen_command(arguments) {
        ListenCommand::Delegate => Ok(run_arguments(arguments)),
        ListenCommand::AtHost => listen_at_host(arguments, configuration),
        ListenCommand::Start { language } => start_listening(language.as_deref(), configuration),
        ListenCommand::Exit(code) => Ok(leave_with(code)),
    }
}
