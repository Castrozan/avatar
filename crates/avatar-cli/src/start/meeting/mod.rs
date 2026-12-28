mod chrome;
mod claim;
mod events;
mod list;
mod pace;
mod pages;
mod room;
mod run;
mod shelf;

use std::io;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::support::configuration::Configuration;
use room::{ListenProgramRoom, MacCallRoom};

#[derive(Args)]
pub(crate) struct MeetingOptions {
    #[command(subcommand)]
    action: MeetingAction,
}

#[derive(Subcommand)]
enum MeetingAction {
    #[command(
        about = "Hear the call without speaking and record the meeting until it ends",
        after_help = "Chrome asks the user to allow it: without Allow in the first minute, speakers stay unnamed."
    )]
    Start(MeetingStart),
    #[command(about = "End the running meeting")]
    Stop,
    #[command(about = "List the recorded meetings, newest first")]
    List(MeetingList),
}

#[derive(Args)]
struct MeetingStart {
    #[arg(long, help = "Title to keep with the meeting")]
    title: Option<String>,
    #[arg(long, help = "Language code of the call, such as pt or en")]
    language: Option<String>,
    #[arg(
        long,
        help = "Keep the call off ElevenLabs: Hex transcribes it on this machine"
    )]
    local_only: bool,
    #[arg(
        long,
        default_value_t = 4.0,
        help = "Seconds between readings of the call page"
    )]
    poll: f64,
}

#[derive(Args)]
struct MeetingList {
    #[arg(long, default_value_t = 20, help = "Most meetings to list")]
    limit: usize,
}

pub(crate) fn run(options: &MeetingOptions, configuration: &Configuration) -> ExitCode {
    run::carry_out(&options.action, configuration, &mut ListenProgramRoom)
}

pub(crate) fn run_on_mac(
    options: &MeetingOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let mut room = MacCallRoom::new(crate::mac::room(configuration)?);
    Ok(run::carry_out(&options.action, configuration, &mut room))
}
