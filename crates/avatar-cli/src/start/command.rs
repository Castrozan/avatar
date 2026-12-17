use std::process::ExitCode;

use clap::Subcommand;

use super::StartOptions;
use super::listen::{self, ListenOptions};
use super::notes::{self, NotesOptions};
use crate::support::configuration::Configuration;

#[derive(Subcommand)]
pub(crate) enum MeetingCommand {
    #[command(about = "Control the meeting listener")]
    Listen(ListenOptions),
    #[command(about = "Take silent notes of a meeting: speakers, shared screens and digests")]
    Notes(NotesOptions),
    #[command(about = "Start the avatar meeting devices and services")]
    Start(StartOptions),
}

impl MeetingCommand {
    pub(crate) fn run(self, configuration: &Configuration) -> ExitCode {
        match self {
            Self::Listen(options) => listen::run(&options),
            Self::Notes(options) => notes::run(&options),
            Self::Start(options) => super::run(&options, configuration),
        }
    }
}
