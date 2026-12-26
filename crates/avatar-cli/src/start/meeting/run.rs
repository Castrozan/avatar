use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_seat::meetings::recording::ports::{CallRoom, Ports};
use avatar_seat::meetings::recording::recorder::{
    Settings, record_meeting, write_final_transcript,
};
use serde_json::json;

use super::chrome::{ChromeMeetingPage, browser_directory};
use super::claim::{Claim, claim, stop_the_holder};
use super::events::StandardEvents;
use super::list::print_meetings;
use super::pace::SystemPace;
use super::shelf::DirectoryShelf;
use super::{MeetingAction, MeetingStart};
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use crate::tools::transcription::final_transcript::HexFinalTranscriber;
use crate::tools::transcription::turn_voices::TurnVoices;

pub(super) fn carry_out(
    action: &MeetingAction,
    configuration: &Configuration,
    room: &mut dyn CallRoom,
) -> ExitCode {
    let outcome = match action {
        MeetingAction::Start(start) => record(start, configuration, room),
        MeetingAction::Stop => stop(),
        MeetingAction::List(list) => print_meetings(list.limit),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => refuse(&message),
    }
}

fn refuse(message: &str) -> ExitCode {
    let _ = writeln!(io::stderr(), "{message}");
    ExitCode::FAILURE
}

fn stop() -> Result<(), String> {
    let stopped = stop_the_holder(&session_directory())?;
    let state = if stopped { "stopped" } else { "not_running" };
    let _ = writeln!(io::stdout(), "{}", json!({ "meeting": state }));
    Ok(())
}

fn record(
    start: &MeetingStart,
    configuration: &Configuration,
    room: &mut dyn CallRoom,
) -> Result<(), String> {
    let claim = claim(&session_directory())?;
    let archive = open_archive(&default_path())?;
    let signals = SystemPace::stopping_on_signals();
    let mut pace = signals.map_err(|failure| failure.to_string())?;
    let mut call_page = call_page(configuration)?;
    let transcriber = final_transcriber(start, configuration)?;
    let page = (&mut call_page, &mut pace);
    record_into(start, (room, &archive), page, (transcriber, claim))
}

fn call_page(configuration: &Configuration) -> Result<ChromeMeetingPage, String> {
    let directory = browser_directory(configuration.meeting.browser_directory.as_deref());
    ChromeMeetingPage::unconnected(directory).map_err(|failure| failure.to_string())
}

fn record_into(
    start: &MeetingStart,
    (room, archive): (&mut dyn CallRoom, &SqliteArchive),
    (call_page, pace): (&mut ChromeMeetingPage, &mut SystemPace),
    (mut transcriber, claim): (HexFinalTranscriber, Claim),
) -> Result<(), String> {
    let mut ports = Ports {
        page: call_page,
        room,
        archive,
        shelf: &mut DirectoryShelf::in_the_state_directory(),
        announcer: &mut StandardEvents,
        pace,
        final_transcriber: &mut transcriber,
    };
    record_then_transcribe(&mut ports, start, claim)
}

fn final_transcriber(
    start: &MeetingStart,
    configuration: &Configuration,
) -> Result<HexFinalTranscriber, String> {
    let voices = TurnVoices::new(configuration);
    let transcriber = HexFinalTranscriber::new(start.language.clone(), voices);
    transcriber.map_err(|failure| failure.to_string())
}

fn record_then_transcribe(
    ports: &mut Ports,
    start: &MeetingStart,
    claim: Claim,
) -> Result<(), String> {
    let recorded = record_meeting(ports, &settings_of(start))?;
    drop(claim);
    write_final_transcript(&recorded, ports);
    recorded.ending.map(drop)
}

fn open_archive(path: &Path) -> Result<SqliteArchive, String> {
    SqliteArchive::open(path).map_err(|failure| failure.to_string())
}

fn settings_of(start: &MeetingStart) -> Settings {
    Settings {
        poll_seconds: start.poll,
        title: start.title.clone(),
        language: start.language.clone(),
        local_only: start.local_only,
    }
}
