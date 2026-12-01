use std::io::{self, Write};
use std::process::ExitCode;

use avatar_seat::meetings::notes::ports::{Notebook, Ports};
use avatar_seat::meetings::notes::taker::{Ending, Settings, take_notes};
use serde_json::json;

use super::chrome::ChromeMeetingPage;
use super::hearing::TranscriptHearing;
use super::notebook::DirectoryNotebook;
use super::pace::SystemPace;
use super::record::{claim, stop_the_holder};
use super::room::NotesRoom;
use super::{NotesAction, NotesStart};
use crate::support::runtime::session_directory;

const NOTICE: &str = "ElevenLabs transcribes this call in the cloud: tell the people in it.";

pub(super) fn carry_out(action: &NotesAction, room: &mut dyn NotesRoom) -> ExitCode {
    let outcome = match action {
        NotesAction::Start(start) => take(start, room),
        NotesAction::Stop => stop(),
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
    let _ = writeln!(io::stdout(), "{}", json!({ "notes": state }));
    Ok(())
}

fn take(start: &NotesStart, room: &mut dyn NotesRoom) -> Result<(), String> {
    let _claim = claim(&session_directory())?;
    let created = DirectoryNotebook::create(&start.output);
    let mut notebook = created.map_err(|failure| failure.to_string())?;
    let signals = SystemPace::stopping_on_signals();
    let mut pace = signals.map_err(|failure| failure.to_string())?;
    room.begin(start.language.as_deref())?;
    let taken = follow_the_call(start, room, &mut notebook, &mut pace);
    room.end().and(taken.map(|_| ()))
}

fn follow_the_call(
    start: &NotesStart,
    room: &mut dyn NotesRoom,
    notebook: &mut DirectoryNotebook,
    pace: &mut SystemPace,
) -> Result<Ending, String> {
    let mut call_page = connected_page(notebook, pace)?;
    let mut hearing = TranscriptHearing::new(&session_directory(), room);
    let mut ports = Ports {
        page: &mut call_page,
        hearing: &mut hearing,
        notebook,
        pace,
    };
    Ok(take_notes(&mut ports, settings_of(start)))
}

fn connected_page(
    notebook: &mut DirectoryNotebook,
    pace: &mut SystemPace,
) -> Result<ChromeMeetingPage, String> {
    let output = notebook.directory().display().to_string();
    notebook.announce(&json!({"notes": "started", "output": output, "notice": NOTICE}));
    let connected = ChromeMeetingPage::connect(pace);
    let call_page = connected.map_err(|failure| failure.to_string())?;
    if let Some(reason) = call_page.unavailable_reason() {
        notebook.announce(&json!({"notes": "page_unavailable", "reason": reason}));
    }
    Ok(call_page)
}

const fn settings_of(start: &NotesStart) -> Settings {
    Settings {
        poll_seconds: start.poll,
        digest_seconds: start.interval,
    }
}
