use std::io::{self, Write};
use std::process::ExitCode;

use avatar_mac::meeting::{ListenCommand, listen_command, listen_to_the_call};

use super::finish;
use crate::mac::room::{code_of, room};
use crate::start::listen::run_arguments;

const LISTEN_USAGE: &str = "usage: avatar listen start [-h] [--language LANGUAGE]";

fn start_listening(language: Option<&str>) -> io::Result<ExitCode> {
    let mut room = room()?;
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

pub(crate) fn listen(arguments: &[String]) -> io::Result<ExitCode> {
    match listen_command(arguments) {
        ListenCommand::Delegate => Ok(run_arguments(arguments)),
        ListenCommand::Start { language } => start_listening(language.as_deref()),
        ListenCommand::Exit(code) => Ok(leave_with(code)),
    }
}
