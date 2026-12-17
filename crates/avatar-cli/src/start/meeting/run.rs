use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_seat::meetings::recording::ports::{CallRoom, Ports};
use avatar_seat::meetings::recording::recorder::{Settings, record_meeting};
use serde_json::json;

use super::chrome::{ChromeMeetingPage, browser_directory};
use super::claim::{claim, stop_the_holder};
use super::events::StandardEvents;
use super::list::print_meetings;
use super::pace::SystemPace;
use super::shelf::DirectoryShelf;
use super::{MeetingAction, MeetingStart};
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;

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
    let _claim = claim(&session_directory())?;
    let archive = open_archive(&default_path())?;
    let signals = SystemPace::stopping_on_signals();
    let mut pace = signals.map_err(|failure| failure.to_string())?;
    let directory = browser_directory(configuration.meeting.browser_directory.as_deref());
    let connected = ChromeMeetingPage::connect(&mut pace, directory);
    let mut call_page = connected.map_err(|failure| failure.to_string())?;
    record_into(start, (room, &archive), (&mut call_page, &mut pace))
}

fn record_into(
    start: &MeetingStart,
    (room, archive): (&mut dyn CallRoom, &SqliteArchive),
    (call_page, pace): (&mut ChromeMeetingPage, &mut SystemPace),
) -> Result<(), String> {
    let (mut shelf, mut events) = (DirectoryShelf::in_the_state_directory(), StandardEvents);
    let mut ports = Ports {
        page: call_page,
        room,
        archive,
        shelf: &mut shelf,
        announcer: &mut events,
        pace,
    };
    record_meeting(&mut ports, &settings_of(start)).map(drop)
}

fn open_archive(path: &Path) -> Result<SqliteArchive, String> {
    SqliteArchive::open(path).map_err(|failure| failure.to_string())
}

fn settings_of(start: &MeetingStart) -> Settings {
    Settings {
        poll_seconds: start.poll,
        title: start.title.clone(),
        language: start.language.clone(),
    }
}
