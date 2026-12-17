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
use crate::support::runtime::session_directory;
use crate::talk::{TalkBoundaries, end_a_listening_command_with_its_caller};

type MacBoundaries = TalkBoundaries<LaunchdTalkUnits, LaunchdTalkListener>;

fn boundaries() -> MacBoundaries {
    let directory = session_directory();
    let listener = LaunchdTalkListener::on_this_mac(directory.clone());
    TalkBoundaries::with_parts(directory, LaunchdTalkUnits::on_this_mac(), listener)
}

fn host() -> io::Result<MacHostTalk<MacBoundaries>> {
    Ok(MacHostTalk {
        boundary: boundaries(),
        config: seat_config()?,
    })
}

fn run_with(
    seat: &mut impl MacTalkRoom,
    host: &mut MacHostTalk<MacBoundaries>,
    arguments: &[String],
) -> ExitCode {
    let mut live = MacLiveOpening {
        boundary: boundaries(),
    };
    code_of(run_talk(seat, host, &mut live, arguments))
}

pub(crate) fn run(arguments: &[String]) -> io::Result<ExitCode> {
    end_a_listening_command_with_its_caller(arguments);
    let mut host = host()?;
    let mut seat = room()?.with_talk(boundaries());
    Ok(run_with(&mut seat, &mut host, arguments))
}
