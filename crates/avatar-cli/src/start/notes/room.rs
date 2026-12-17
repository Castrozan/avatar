use std::io;
use std::process::{Command, Output, Stdio};

use avatar_mac::meeting::{MeetingRoom, begin_note_taking, end_note_taking, hears_the_call};
use serde_json::Value;

const AVATAR_PROGRAM: &str = "avatar";
const LISTEN_COMMAND: &str = "listen";
const LISTEN_NAME: &str = "avatar listen";
const MEETING_PURPOSE: &str = "meeting";
const MEETING_RUNNING: &str = "A meeting is already being heard; run avatar listen stop first";

pub(super) trait NotesRoom {
    fn begin(&mut self, language: Option<&str>) -> Result<(), String>;
    fn end(&mut self) -> Result<(), String>;
    fn hears_the_call(&mut self) -> bool;
}

pub(super) struct ListenProgramRoom;

fn run_listen(arguments: &[&str]) -> io::Result<Output> {
    Command::new(AVATAR_PROGRAM)
        .arg(LISTEN_COMMAND)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
}

fn listen(arguments: &[&str]) -> Result<Output, String> {
    let output = run_listen(arguments).map_err(|failure| format!("{LISTEN_NAME}: {failure}"))?;
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!("{LISTEN_NAME} {} failed", arguments.join(" ")))
    }
}

fn hears_a_meeting(status: &Output) -> bool {
    let report: Value = serde_json::from_slice(&status.stdout).unwrap_or_default();
    report["listening"] == true && report["purpose"] == MEETING_PURPOSE
}

fn start_listening(language: Option<&str>) -> Result<(), String> {
    if hears_the_call_through_the_program() {
        return Err(MEETING_RUNNING.to_owned());
    }
    let language = language.map(|code| ["--language", code]);
    let chosen = language.iter().flatten().copied();
    let arguments: Vec<&str> = std::iter::once("start").chain(chosen).collect();
    listen(&arguments).map(|_| ())
}

fn hears_the_call_through_the_program() -> bool {
    listen(&["status"]).is_ok_and(|status| hears_a_meeting(&status))
}

impl NotesRoom for ListenProgramRoom {
    fn begin(&mut self, language: Option<&str>) -> Result<(), String> {
        start_listening(language)
    }

    fn end(&mut self) -> Result<(), String> {
        listen(&["stop"]).map(|_| ())
    }

    fn hears_the_call(&mut self) -> bool {
        hears_the_call_through_the_program()
    }
}

pub(super) struct MacNotesRoom<Room> {
    room: Room,
}

impl<Room: MeetingRoom> MacNotesRoom<Room> {
    pub(super) const fn new(room: Room) -> Self {
        Self { room }
    }
}

impl<Room: MeetingRoom> NotesRoom for MacNotesRoom<Room> {
    fn begin(&mut self, language: Option<&str>) -> Result<(), String> {
        begin_note_taking(&mut self.room, language).map_err(|failure| failure.message)
    }

    fn end(&mut self) -> Result<(), String> {
        end_note_taking(&mut self.room).map_err(|failure| failure.message)
    }

    fn hears_the_call(&mut self) -> bool {
        hears_the_call(&mut self.room)
    }
}
