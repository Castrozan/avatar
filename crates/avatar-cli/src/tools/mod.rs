use std::io::{self, Write};
use std::process::ExitCode;

use avatar_floor::protocol::json_lines::run_json_lines as run_floor_json_lines;
use avatar_routing::names::vocabulary::frequency_ranks;
use avatar_routing::protocol::json_lines::run_json_lines as run_routing_json_lines;
use clap::Subcommand;

mod assets;
pub(crate) mod audio;
pub(crate) mod browser;
mod control;
mod dispatch;
pub(crate) mod hosts;
pub(crate) mod interruption;
pub(crate) mod stop;
pub(crate) mod transcription;

use assets::serve::{self, ServeOptions};
use assets::setup::{self, SetupOptions};
use audio::AudioOptions;
use browser::BrowserOptions;
use control::ControlOptions;
use dispatch::DispatchOptions;
use hosts::HostCommand;
use transcription::transcript::{self, TranscriptOptions};

use crate::support::configuration::Configuration;

#[derive(Subcommand)]
pub(crate) enum ToolCommand {
    #[command(about = "Answer routing JSON-lines requests from stdin")]
    Routing,
    #[command(about = "Answer floor JSON-lines requests from stdin")]
    Floor,
    #[command(about = "Serve the avatar control WebSocket server until interrupted")]
    Control(ControlOptions),
    #[command(
        name = "command",
        about = "Send one command to the avatar control server and print its answer"
    )]
    Dispatch(DispatchOptions),
    #[command(
        about = "Serve the renderer, from assets.renderer_root or the embedded files, without caching"
    )]
    Serve(ServeOptions),
    #[command(about = "Run the owned avatar browser: supervise URL, endpoint, stop or controls")]
    Browser(BrowserOptions),
    #[command(about = "Download the speech, turn and renderer assets into the data directory")]
    Setup(SetupOptions),
    #[command(about = "Operate the avatar audio graph and print its state as JSON")]
    Audio(AudioOptions),
    #[command(about = "Transcribe 16 kHz mono PCM from stdin through the local Hex server")]
    Transcribe,
    #[command(about = "Print the heard lines kept in the transcript archive as JSON lines")]
    Transcript(TranscriptOptions),
    #[command(flatten)]
    Host(HostCommand),
}

impl ToolCommand {
    pub(crate) fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Routing => routing(configuration),
            Self::Floor => floor(),
            Self::Control(options) => succeed(control::run(&options, configuration)),
            Self::Dispatch(options) => dispatch::run(&options, configuration),
            Self::Serve(options) => succeed(serve::run(&options, configuration)),
            Self::Browser(options) => succeed(browser::run(&options)),
            Self::Host(command) => command.run(configuration),
            other => other.run_local_tools(configuration),
        }
    }

    fn run_local_tools(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Setup(options) => succeed(setup::run(&options, configuration)),
            Self::Audio(options) => audio::run(&options.action),
            Self::Transcript(options) => transcript::run(&options),
            _ => succeed(transcription::pcm::run()),
        }
    }
}

fn routing(configuration: &Configuration) -> io::Result<ExitCode> {
    let vocabulary = frequency_ranks(&configuration.asset_locations());
    succeed(run_routing_json_lines(
        io::stdin().lock(),
        io::stdout().lock(),
        vocabulary.as_ref(),
    ))
}

fn floor() -> io::Result<ExitCode> {
    succeed(run_floor_json_lines(
        io::stdin().lock(),
        io::stdout().lock(),
    ))
}

pub(crate) fn succeed(outcome: io::Result<()>) -> io::Result<ExitCode> {
    outcome.map(|()| ExitCode::SUCCESS)
}

pub(crate) fn report(error: &io::Error) -> ExitCode {
    let _ = writeln!(io::stderr(), "avatar: {error}");
    ExitCode::FAILURE
}
