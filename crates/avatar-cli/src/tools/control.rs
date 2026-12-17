use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::PathBuf;

use crate::support::configuration::Configuration;
use crate::tools::interruption::Interruption;
use avatar_control::control::{ControlEnvironment, ControlServer, ControlServerSettings};
use avatar_control::server::{DiscardingSpeechPort, SpeechPort};
use avatar_control::speaking::runtime::speech_port_from_environment;
use avatar_control::synthesis::assembly::SpeechVoiceSettings;
use clap::Args;
use tokio::runtime::Builder;

#[derive(Args)]
pub(crate) struct ControlOptions {
    #[arg(
        long,
        help = "Listen here instead of 127.0.0.1 on the configured websocket port"
    )]
    address: Option<SocketAddr>,
    #[arg(long, help = "Accept speak commands without speaking them")]
    discard_speech: bool,
}

pub(crate) fn run(options: &ControlOptions, configuration: &Configuration) -> io::Result<()> {
    Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(start(options, configuration))
}

async fn start(options: &ControlOptions, configuration: &Configuration) -> io::Result<()> {
    let settings = settings(options, configuration)?;
    if options.discard_speech {
        return serve_until_interrupted(settings, DiscardingSpeechPort).await;
    }
    let voices = configuration.speech_voice_settings();
    serve_until_interrupted(settings, real_speech_port(&voices).await?).await
}

fn control_environment(configuration: &Configuration) -> io::Result<ControlEnvironment> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("HOME is not set"))?;
    Ok(ControlEnvironment::new(
        configuration.control_ports(),
        configuration.voice.audio_monitor.clone(),
        &home,
    ))
}

fn settings(
    options: &ControlOptions,
    configuration: &Configuration,
) -> io::Result<ControlServerSettings> {
    let environment = control_environment(configuration)?;
    let mut settings = ControlServerSettings::from_environment(environment);
    if let Some(address) = options.address {
        settings.websocket_address = address;
    }
    Ok(settings)
}

async fn real_speech_port(voices: &SpeechVoiceSettings) -> io::Result<impl SpeechPort> {
    speech_port_from_environment(voices)
        .await
        .map_err(|error| io::Error::other(error.to_string()))
}

async fn serve_until_interrupted<Port: SpeechPort>(
    settings: ControlServerSettings,
    speech_port: Port,
) -> io::Result<()> {
    let mut interruption = Interruption::listen()?;
    let server = ControlServer::start(settings, speech_port).await?;
    announce(&server)?;
    interruption.arrived().await;
    server.shutdown().await;
    Ok(())
}

fn announce(server: &ControlServer) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", server.websocket_address())?;
    writeln!(stdout, "{}", server.http_address())
}
