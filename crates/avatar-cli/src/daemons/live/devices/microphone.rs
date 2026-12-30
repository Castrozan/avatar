use std::io;
use std::io::ErrorKind::UnexpectedEof;
use std::num::NonZeroUsize;
use std::process::Stdio;
use std::time::Duration;

use avatar_listening::listener::capture::{discord_command, hearing_device, is_discord_device};
use avatar_listening::listener::session::bots_of_directory;
use avatar_live::session::RATE;
use avatar_room_audio::resampler::BandLimitedResampler;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};

use crate::daemons::live::voice::VoiceHandle;
use crate::support::mac_capture::mac_capture_command;
use crate::support::runtime::session_directory;

const RELAUNCH_WAIT: Duration = Duration::from_secs(1);
const CHUNKS_PER_SECOND: u32 = 10;
const SAMPLE_WIDTH_BYTES: usize = 2;
const SEAT_MICROPHONE_RATE: u32 = 16000;

struct Capture {
    command: Vec<String>,
    rate: u32,
    resampler: Option<BandLimitedResampler>,
}

fn parec_command(device: &str) -> Vec<String> {
    let fixed = "--raw --channels=1 --format=s16le --latency-msec=40";
    let client = "--client-name=avatar-live-microphone";
    let line = format!("parec --device={device} --rate={RATE} {fixed} {client}");
    line.split_whitespace().map(str::to_owned).collect()
}

fn rate_of(rate: u32) -> io::Result<NonZeroUsize> {
    let wide = usize::try_from(rate).ok().and_then(NonZeroUsize::new);
    wide.ok_or_else(|| io::Error::other("sample rate must be positive"))
}

fn resampled(command: Vec<String>) -> io::Result<Capture> {
    let rates = (rate_of(SEAT_MICROPHONE_RATE)?, rate_of(RATE)?);
    let resampler = BandLimitedResampler::new(rates.0, rates.1).map_err(io::Error::other)?;
    Ok(Capture {
        command,
        rate: SEAT_MICROPHONE_RATE,
        resampler: Some(resampler),
    })
}

fn machine_capture(device: &str) -> io::Result<Capture> {
    if cfg!(target_os = "macos") {
        return resampled(mac_capture_command(device));
    }
    Ok(Capture {
        command: parec_command(device),
        rate: RATE,
        resampler: None,
    })
}

fn capture_of(device: &str) -> io::Result<Capture> {
    match device {
        discord if is_discord_device(discord) => resampled(discord_command(discord)),
        other => machine_capture(other),
    }
}

fn ended_with_the_call(device: &str, ended: io::Result<()>) -> io::Result<()> {
    match ended {
        Err(failure) if is_discord_device(device) && failure.kind() == UnexpectedEof => Ok(()),
        other => other,
    }
}

fn start_recorder(command: &[String]) -> io::Result<Child> {
    let (program, arguments) = command.split_first().ok_or(io::ErrorKind::InvalidInput)?;
    Command::new(program)
        .args(arguments)
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
}

fn chunk_bytes(rate: u32) -> usize {
    let samples = usize::try_from(rate / CHUNKS_PER_SECOND).unwrap_or_default();
    samples * SAMPLE_WIDTH_BYTES
}

fn converted(resampler: &mut Option<BandLimitedResampler>, chunk: &[u8]) -> io::Result<Vec<u8>> {
    match resampler {
        Some(resampler) => resampler.resample_pcm(chunk).map_err(io::Error::other),
        None => Ok(chunk.to_vec()),
    }
}

async fn forward(
    mut output: ChildStdout,
    mut capture: Capture,
    voice: &VoiceHandle,
) -> io::Result<()> {
    let mut chunk = vec![0; chunk_bytes(capture.rate)];
    loop {
        output.read_exact(&mut chunk).await?;
        voice.send_audio(converted(&mut capture.resampler, &chunk)?);
    }
}

fn heard_through(device: &str) -> String {
    if is_discord_device(device) {
        hearing_device(device, &bots_of_directory(&session_directory()))
    } else {
        device.to_owned()
    }
}

fn some_bot_remains(device: &str) -> bool {
    is_discord_device(device) && !bots_of_directory(&session_directory()).is_empty()
}

fn moved_to_another_bot(device: &str, heard: &str, ended: &io::Result<()>) -> bool {
    matches!(ended, Err(failure) if failure.kind() == UnexpectedEof)
        && some_bot_remains(device)
        && heard_through(device) != heard
}

pub(crate) async fn stream_microphone(device: String, voice: VoiceHandle) -> io::Result<()> {
    loop {
        let heard = heard_through(&device);
        let capture = capture_of(&heard)?;
        let mut recorder = start_recorder(&capture.command)?;
        let output = recorder.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let ended = forward(output, capture, &voice).await;
        if !moved_to_another_bot(&device, &heard, &ended) {
            return ended_with_the_call(&device, ended);
        }
        tokio::time::sleep(RELAUNCH_WAIT).await;
    }
}
