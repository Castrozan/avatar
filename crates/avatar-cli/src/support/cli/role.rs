use std::io;
use std::process::ExitCode;

use avatar_conversation::talk::cli::arguments::parse_talk_arguments;
use clap::Subcommand;

use crate::doctor::DoctorOptions;
use crate::start::StartOptions;
use crate::start::listen::ListenOptions;
use crate::start::meeting::MeetingOptions;
use crate::support::configuration::{Configuration, Role};
use crate::support::opening::wait_while_opening;
use crate::support::runtime::session_directory;
use crate::wake::WakeOptions;
use crate::{mac, talk};

mod host;
mod remote;

#[derive(Subcommand)]
pub(super) enum RoleCommand {
    #[command(about = "Start the avatar meeting devices and services")]
    Start(StartOptions),
    #[command(about = "Stop the avatar services and tear down the audio graph")]
    Stop,
    #[command(about = "Open the avatar controls")]
    Controls,
    #[command(about = "Control the meeting listener")]
    Listen(ListenOptions),
    #[command(about = "Record a meeting in the transcript archive: speakers and shared screens")]
    Meeting(MeetingOptions),
    #[command(about = "Listen for wake phrases, or answer a wake query")]
    Wake(WakeOptions),
    #[command(about = "Check the avatar's units, transcriber and seat and print the findings")]
    Doctor(DoctorOptions),
}

impl RoleCommand {
    pub(super) fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match configuration.machine.role {
            Role::Host => host::run(self, configuration),
            Role::Remote => remote::run(self, configuration),
        }
    }
}

pub(super) fn converse(
    configuration: &Configuration,
    arguments: &[String],
) -> io::Result<ExitCode> {
    parse_talk_arguments(arguments).unwrap_or_else(|unusable| unusable.exit());
    wait_while_opening(&session_directory(), arguments);
    match configuration.machine.role {
        Role::Host => Ok(talk::run(arguments, configuration)),
        Role::Remote => mac::talk::run(arguments, configuration),
    }
}
