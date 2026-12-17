use std::io;
use std::process::ExitCode;

use avatar_mac::edge::room::MacRoom;
use avatar_mac::failure::Failure;
use avatar_mac::meeting::carry_out_verb;
use avatar_mac::session::Console;

mod listening;

pub(crate) use listening::listen;

use super::room::{code_of, room};
use crate::support::configuration::Configuration;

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

pub(crate) fn carry_out(
    arguments: &[String],
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let mut room = room(configuration)?;
    let outcome = carry_out_verb(&mut room, arguments);
    Ok(finish(&mut room, outcome))
}
