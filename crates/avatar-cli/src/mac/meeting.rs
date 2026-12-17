use std::io::{self, Write};
use std::process::ExitCode;

use avatar_mac::edge::room::MacRoom;
use avatar_mac::failure::Failure;
use avatar_mac::meeting::{ListenCommand, carry_out_verb, listen_command, listen_to_the_call};
use avatar_mac::session::Console;
use clap::{Args, Subcommand};

use super::room::{code_of, room};
use crate::start::listen::run_arguments;
use crate::start::notes::{self, NotesOptions};
use crate::support::configuration::Configuration;

const LISTEN_USAGE: &str = "usage: avatar-listen start [-h] [--language LANGUAGE]";

#[derive(Args)]
#[command(disable_help_flag = true, disable_version_flag = true)]
pub(crate) struct MeetingOptions {
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "start, stop or controls"
    )]
    arguments: Vec<String>,
}

#[derive(Args)]
#[command(disable_help_flag = true, disable_version_flag = true)]
pub(crate) struct ListenCallOptions {
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "start and its options, or any avatar listen command"
    )]
    arguments: Vec<String>,
}

#[derive(Subcommand)]
pub(crate) enum CallAction {
    #[command(
        about = "Listen to the call of the meeting on this Mac, or delegate to avatar listen"
    )]
    Listen(ListenCallOptions),
    #[command(about = "Take silent notes of the meeting on this Mac")]
    Notes(NotesOptions),
}

fn failed(room: &mut MacRoom, failure: &Failure) -> ExitCode {
    room.print_error(&failure.message);
    ExitCode::FAILURE
}

fn finish(room: &mut MacRoom, outcome: Result<i32, Failure>) -> ExitCode {
    match outcome {
        Ok(code) => code_of(code),
        Err(failure) => failed(room, &failure),
    }
}

pub(super) fn run(options: &MeetingOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    let mut room = room(configuration)?;
    let outcome = carry_out_verb(&mut room, &options.arguments);
    Ok(finish(&mut room, outcome))
}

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

fn listen(options: &ListenCallOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    match listen_command(&options.arguments) {
        ListenCommand::Delegate => Ok(run_arguments(&options.arguments)),
        ListenCommand::Start { language } => start_listening(language.as_deref(), configuration),
        ListenCommand::Exit(code) => Ok(leave_with(code)),
    }
}

pub(super) fn follow_the_call(
    action: &CallAction,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    match action {
        CallAction::Listen(options) => listen(options, configuration),
        CallAction::Notes(options) => notes::run_on_mac(options, configuration),
    }
}
