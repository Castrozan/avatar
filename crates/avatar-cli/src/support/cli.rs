use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::daemons::DaemonCommand;
use crate::doctor::switch_latency::{self, SwitchLatencyOptions};
use crate::doctor::{self, DoctorOptions};
use crate::holder::{self, HolderOptions};
use crate::mac::{self, MacOptions};
use crate::start::MeetingCommand;
use crate::support::configuration::Configuration;
use crate::support::search_path::{reenter_with, search_path_lacking};
use crate::talk::{self, TalkOptions};
use crate::tools::{ToolCommand, report};
use crate::wake::{self, WakeOptions};

#[derive(Parser)]
#[command(name = "avatar", version, about = "Avatar command-line tools")]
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
    Conversation(ConversationCommand),
    #[command(flatten)]
    Daemon(DaemonCommand),
}

#[derive(Subcommand)]
enum ConversationCommand {
    #[command(about = "Open, drive and close the avatar voice conversation")]
    Talk(TalkOptions),
    #[command(about = "Hold the avatar's floor for a Hermes profile until the conversation ends")]
    Holder(HolderOptions),
    #[command(about = "Check the avatar's units, transcriber and seat and print the findings")]
    Doctor(DoctorOptions),
    #[command(about = "Listen for wake phrases, or answer a wake query")]
    Wake(WakeOptions),
    #[command(flatten)]
    Meeting(MeetingCommand),
    #[command(
        about = "Run the Mac seat, microphone relay, call capture, playback and meeting commands"
    )]
    Mac(MacOptions),
    #[command(
        name = "switch-latency",
        about = "Time every stage from the end of the user's speech naming another agent to the first audio of that agent's reply"
    )]
    SwitchLatency(SwitchLatencyOptions),
}

impl ConversationCommand {
    fn run(self) -> io::Result<ExitCode> {
        match self {
            Self::Talk(options) => Ok(talk::run(&options)),
            Self::Holder(options) => holder::run(&options),
            Self::Doctor(options) => doctor::run(&options),
            Self::Wake(options) => wake::run(&options),
            Self::Meeting(command) => Ok(command.run()),
            Self::Mac(options) => mac::run(&options),
            Self::SwitchLatency(options) => switch_latency::run(&options),
        }
    }
}

impl Command {
    fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Config => print_configuration(configuration),
            Self::Tool(command) => command.run(),
            Self::Conversation(command) => command.run(),
            Self::Daemon(command) => command.run(),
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
