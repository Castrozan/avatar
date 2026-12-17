use std::io;
use std::process::ExitCode;

use avatar_mac::edge::room::{MacHostTalk, MacLiveOpening};
use avatar_mac::talk::{MacTalkRoom, run as run_talk};
use clap::Args;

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

#[derive(Args)]
#[command(disable_help_flag = true, disable_version_flag = true)]
pub(crate) struct TalkOptions {
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "open, close, status, hear, ask, follow, say, reply, show or hide, then their options"
    )]
    arguments: Vec<String>,
}

fn boundaries(configuration: &Configuration) -> MacBoundaries {
    let directory = session_directory();
    let listener = LaunchdTalkListener::on_this_mac(directory.clone());
    let units = LaunchdTalkUnits::on_this_mac();
    TalkBoundaries::with_parts(directory, units, listener, configuration)
}

fn host(configuration: &Configuration) -> io::Result<MacHostTalk<MacBoundaries>> {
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

pub(super) fn run(options: &TalkOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    end_a_listening_command_with_its_caller(&options.arguments);
    let mut host = host(configuration)?;
    let mut seat = room(configuration)?.with_talk(boundaries(configuration));
    Ok(run_with(
        &mut seat,
        &mut host,
        &options.arguments,
        configuration,
    ))
}
