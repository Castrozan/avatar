use std::io;
use std::process::ExitCode;

use clap::Subcommand;

use discord_voice::DiscordVoiceOptions;
use live::LiveOptions;

use crate::support::configuration::Configuration;

pub(crate) mod discord_voice;
pub(crate) mod listener;
pub(crate) mod live;

#[derive(Subcommand)]
pub(crate) enum DaemonCommand {
    #[command(about = "Run the listener daemon that transcribes the configured audio sources")]
    Listener,
    #[command(about = "Run the live duplex voice bridge to the room holder")]
    Live(LiveOptions),
    #[command(
        name = "discord-voice",
        about = "Join, hear and speak in a Discord voice call through the bot"
    )]
    DiscordVoice(DiscordVoiceOptions),
}

impl DaemonCommand {
    pub(crate) fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Listener => listener::run(configuration).map(|()| ExitCode::SUCCESS),
            Self::Live(options) => live::run(&options, configuration),
            Self::DiscordVoice(options) => discord_voice::run(&options, configuration),
        }
    }
}
