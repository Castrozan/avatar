mod hear;

use std::fs::File;
use std::io::{self, Write};
use std::num::NonZeroU64;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use avatar_discord::bridge::serve;
use avatar_discord::client::{self, SystemBridge};
use avatar_discord::control::{Outcome, Refusal};
use clap::{Args, Subcommand};
use tokio::runtime::Builder;

use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;

const SOCKET_NAME: &str = "discord-voice.sock";
const BRIDGE_THREADS: usize = 2;
const LIVE_VOICE_RATE: u32 = 24000;

#[derive(Args)]
pub(crate) struct DiscordVoiceOptions {
    #[command(subcommand)]
    command: DiscordVoiceCommand,
}

#[derive(Subcommand)]
enum DiscordVoiceCommand {
    #[command(
        about = "Start the bridge when needed and join the listener's voice channel, or the one given by --channel"
    )]
    Join {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
        #[arg(long, value_name = "ID")]
        channel: Option<NonZeroU64>,
    },
    #[command(about = "Print every bot, its channel and who is there")]
    Status {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
    },
    #[command(about = "Leave the call and stop the bridge")]
    Leave {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
    },
    #[command(about = "Play one WAV clip into the call and wait until it ends")]
    Play {
        clip: PathBuf,
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
    },
    #[command(about = "Write the call's voices to stdout as 16 kHz mono signed 16-bit PCM")]
    Capture {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
        #[arg(long)]
        with_bots: bool,
        #[arg(long)]
        separate: bool,
    },
    #[command(about = "Play 16-bit mono PCM from stdin into the call as it arrives")]
    Stream {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
        #[arg(long, default_value_t = LIVE_VOICE_RATE)]
        rate: u32,
    },
    #[command(about = "Print what each person in the call says as JSON lines until the call ends")]
    Hear {
        #[arg(long, value_name = "NAME")]
        bot: Option<String>,
        #[arg(long)]
        with_bots: bool,
        #[arg(long, value_name = "CODE", default_value = "pt")]
        language: String,
        #[arg(long, value_name = "MODEL", default_value = "cohere_transcribe_2")]
        model: String,
    },
    #[command(about = "Run the bridge until the call ends")]
    Serve,
}

impl DiscordVoiceCommand {
    fn run(&self, socket: PathBuf, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Join { bot, channel } => reported(client::join(
                &socket,
                bot.as_deref(),
                *channel,
                &mut SystemBridge::default(),
            )),
            Self::Leave { bot } => reported(client::leave(&socket, bot.as_deref())),
            Self::Play { clip, bot } => reported(client::play(&socket, bot.as_deref(), clip)),
            Self::Status { bot } => status(&socket, bot.as_deref()),
            Self::Capture {
                bot,
                with_bots,
                separate,
            } => capture(&socket, bot.as_deref(), *with_bots, *separate),
            Self::Stream { rate, bot } => stream(&socket, bot.as_deref(), *rate),
            Self::Hear {
                bot,
                with_bots,
                language,
                model,
            } => hear::hear(
                &socket,
                &hear::HearOptions {
                    bot: bot.as_deref(),
                    with_bots: *with_bots,
                    language,
                    model,
                },
                configuration,
            ),
            Self::Serve => serve_the_bridge(socket, configuration),
        }
    }
}

fn printed(line: &str) -> io::Result<()> {
    writeln!(io::stdout(), "{line}")
}

fn reported(outcome: Outcome) -> io::Result<ExitCode> {
    printed(&serde_json::to_string(&outcome)?)?;
    let code = u8::from(!outcome.succeeded());
    Ok(ExitCode::from(code))
}

fn status(socket: &Path, bot: Option<&str>) -> io::Result<ExitCode> {
    printed(&serde_json::to_string(&client::status(socket, bot))?)?;
    Ok(ExitCode::SUCCESS)
}

fn capture(
    socket: &Path,
    bot: Option<&str>,
    with_bots: bool,
    separate: bool,
) -> io::Result<ExitCode> {
    let mut output = File::from(io::stdout().as_fd().try_clone_to_owned()?);
    client::capture(socket, bot, with_bots, separate, &mut output)?;
    Ok(ExitCode::SUCCESS)
}

fn stream(socket: &Path, bot: Option<&str>, rate: u32) -> io::Result<ExitCode> {
    let Ok(mut voice) = client::speak(socket, bot, rate) else {
        return reported(Outcome::refused(Refusal::BridgeNotRunning));
    };
    drop(io::copy(&mut io::stdin().lock(), &mut voice));
    reported(voice.finish())
}

fn serve_the_bridge(socket: PathBuf, configuration: &Configuration) -> io::Result<ExitCode> {
    let bridge = configuration.bridge_configuration(socket)?;
    let mut runtime = Builder::new_multi_thread();
    let runtime = runtime
        .worker_threads(BRIDGE_THREADS)
        .enable_all()
        .build()?;
    runtime.block_on(serve(bridge))?;
    Ok(ExitCode::SUCCESS)
}

pub(crate) fn socket() -> PathBuf {
    session_directory().join(SOCKET_NAME)
}

pub(crate) fn run(
    options: &DiscordVoiceOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    options.command.run(socket(), configuration)
}
