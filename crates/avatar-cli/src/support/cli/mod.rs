use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::chat::{self, ChatOptions};
use crate::daemons::DaemonCommand;
use crate::desktop::{self, DesktopOptions};
use crate::doctor::heard::{self, HeardOptions};
use crate::doctor::switch_latency::{self, SwitchLatencyOptions};
use crate::holder::{self, HolderOptions};
use crate::initiative::{self, InitiativeOptions};
use crate::mac::{self, MacOptions};
use crate::play::{self, PlayOptions};
use crate::support::configuration::Configuration;
use crate::support::search_path::{reenter_with, search_path_lacking};
use crate::talk::conversation_commands;
use crate::tools::{ToolCommand, report};

mod role;

use role::{RoleCommand, converse};

#[derive(Parser)]
#[command(
    name = "avatar",
    version,
    about = "Avatar command-line tools",
    after_help = conversation_commands()
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Print this machine's effective avatar configuration")]
    Config,
    #[command(flatten)]
    Tool(ToolCommand),
    #[command(flatten)]
    Role(RoleCommand),
    #[command(flatten)]
    Service(ServiceCommand),
    #[command(flatten)]
    Daemon(DaemonCommand),
    #[command(external_subcommand)]
    Conversation(Vec<String>),
}

#[derive(Subcommand)]
enum ServiceCommand {
    #[command(about = "Hold the avatar's floor for a Hermes profile until the conversation ends")]
    Holder(HolderOptions),
    #[command(about = "Run the Mac seat, microphone relay, call capture, playback and seat holder")]
    Mac(MacOptions),
    #[command(
        name = "switch-latency",
        about = "Time every stage from the end of the user's speech naming another agent to the first audio of that agent's reply"
    )]
    SwitchLatency(SwitchLatencyOptions),
    #[command(
        about = "Show what the room heard, cut and judged in the last minutes, and how to change it"
    )]
    Heard(HeardOptions),
    #[command(about = "Play a game: open the table, act and hear the next turn")]
    Play(PlayOptions),
    #[command(about = "Read a live stream's chat: print the messages worth answering as JSON lines")]
    Chat(ChatOptions),
    #[command(about = "Stand the character on the desktop, over every window")]
    Desktop(DesktopOptions),
    #[command(about = "Let the agent holding the conversation speak first in a lull, or stop it")]
    Initiative(InitiativeOptions),
}

impl ServiceCommand {
    fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Holder(options) => holder::run(&options, configuration),
            Self::Mac(options) => mac::run(&options, configuration),
            Self::SwitchLatency(options) => switch_latency::run(&options),
            Self::Heard(options) => heard::run(&options, configuration),
            Self::Play(options) => play::run(options, configuration),
            Self::Chat(options) => chat::run(options),
            Self::Desktop(options) => desktop::run(&options, configuration),
            Self::Initiative(options) => initiative::run(&options),
        }
    }
}

impl Command {
    fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Config => print_configuration(configuration),
            Self::Tool(command) => command.run(configuration),
            Self::Role(command) => command.run(configuration),
            Self::Service(command) => command.run(configuration),
            Self::Daemon(command) => command.run(configuration),
            Self::Conversation(arguments) => converse(configuration, &arguments),
        }
    }
}

fn print_configuration(configuration: &Configuration) -> io::Result<ExitCode> {
    let rendered = configuration.render().map_err(io::Error::other)?;
    writeln!(io::stdout().lock(), "{rendered}")?;
    Ok(ExitCode::SUCCESS)
}

fn run_with_configuration(command: Command) -> io::Result<ExitCode> {
    let configuration = Configuration::load()?;
    let configured = &configuration.programs.search_path;
    if let Some(search_path) = search_path_lacking(configured, std::env::var_os("PATH")) {
        return Err(reenter_with(search_path));
    }
    command.run(&configuration)
}

pub(crate) fn run() -> ExitCode {
    match run_with_configuration(Cli::parse().command) {
        Ok(code) => code,
        Err(error) => report(&error),
    }
}
