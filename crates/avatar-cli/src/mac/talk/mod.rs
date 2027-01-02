use std::io;
use std::process::ExitCode;

use avatar_conversation::talk::cli::forwarded_from_this_machine;
use avatar_mac::edge::room::MacLiveOpening;
use avatar_mac::talk::run as run_talk;

mod listener;
mod units;

use listener::LaunchdTalkListener;
use units::LaunchdTalkUnits;

use super::room::{code_of, room};
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use crate::talk::{TalkBoundaries, end_a_listening_command_with_its_caller};

const CLOSING: &str = "close";

type MacBoundaries = TalkBoundaries<LaunchdTalkUnits, LaunchdTalkListener>;

fn boundaries(configuration: &Configuration) -> MacBoundaries {
    let directory = session_directory();
    let listener = LaunchdTalkListener::on_this_mac(directory.clone());
    let units = LaunchdTalkUnits::on_this_mac();
    TalkBoundaries::with_parts(directory, units, listener, configuration)
}

pub(crate) fn run(arguments: &[String], configuration: &Configuration) -> io::Result<ExitCode> {
    end_a_listening_command_with_its_caller(arguments);
    let mut boundary = boundaries(configuration);
    if let Some(code) = forwarded_from_this_machine(&mut boundary, arguments) {
        return Ok(code_of(code));
    }
    let mut room = room(configuration)?.with_talk(boundary);
    let mut live = MacLiveOpening {
        boundary: boundaries(configuration),
    };
    let code = run_talk(&mut room, &mut live, arguments);
    if arguments.first().is_some_and(|verb| verb == CLOSING) && crate::stage::is_in_use()? {
        super::start_renderer(configuration)?;
    }
    Ok(code_of(code))
}
