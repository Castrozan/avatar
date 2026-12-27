use std::io;
use std::process::ExitCode;

use avatar_mac::edge::room::{MacHostTalk, MacLiveOpening};
use avatar_mac::talk::{MacTalkRoom, run as run_talk};

mod listener;
mod units;

use listener::LaunchdTalkListener;
use units::LaunchdTalkUnits;

use super::environment::seat_config;
use super::room::{code_of, room};
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use crate::talk::{TalkBoundaries, end_a_listening_command_with_its_caller};

type MacBoundaries = TalkBoundaries<LaunchdTalkUnits, LaunchdTalkListener>;

fn boundaries(configuration: &Configuration) -> MacBoundaries {
    let directory = session_directory();
    let listener = LaunchdTalkListener::on_this_mac(directory.clone());
    let units = LaunchdTalkUnits::on_this_mac();
    TalkBoundaries::with_parts(directory, units, listener, configuration)
}

pub(super) fn host(configuration: &Configuration) -> io::Result<MacHostTalk<MacBoundaries>> {
    Ok(MacHostTalk {
        boundary: boundaries(configuration),
        config: seat_config(configuration)?,
    })
}

fn run_with(
    seat: &mut impl MacTalkRoom,
    host: &mut MacHostTalk<MacBoundaries>,
    arguments: &[String],
    configuration: &Configuration,
) -> ExitCode {
    let mut live = MacLiveOpening {
        boundary: boundaries(configuration),
    };
    code_of(run_talk(seat, host, &mut live, arguments))
}

pub(crate) fn run(arguments: &[String], configuration: &Configuration) -> io::Result<ExitCode> {
    end_a_listening_command_with_its_caller(arguments);
    let mut host = host(configuration)?;
    let mut seat = room(configuration)?.with_talk(boundaries(configuration));
    Ok(run_with(&mut seat, &mut host, arguments, configuration))
}
