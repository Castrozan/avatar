use std::io;
use std::process::{Command, Output, Stdio};

use avatar_mac::meeting::{
    MeetingRoom, begin_hearing_the_call, end_hearing_the_call, hears_the_call,
};
use avatar_seat::meetings::recording::ports::{CallRoom, Listening};
use serde_json::Value;

const AVATAR_PROGRAM: &str = "avatar";
const LISTEN_COMMAND: &str = "listen";
const LISTEN_NAME: &str = "avatar listen";
const MEETING_PURPOSE: &str = "meeting";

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
    let language = language.map(|code| ["--language", code]);
    let chosen = language.iter().flatten().copied();
    let arguments: Vec<&str> = std::iter::once("start").chain(chosen).collect();
    listen(&arguments).map(|_| ())
}

fn hears_the_call_through_the_program() -> bool {
    listen(&["status"]).is_ok_and(|status| hears_a_meeting(&status))
}

impl CallRoom for ListenProgramRoom {
    fn begin(&mut self, language: Option<&str>) -> Result<Listening, String> {
        let adopted = hears_the_call_through_the_program().then_some(Listening::Adopted);
        adopted.map_or_else(
            || start_listening(language).map(|()| Listening::Started),
            Ok,
        )
    }

    fn end(&mut self) -> Result<(), String> {
        listen(&["stop"]).map(|_| ())
    }

    fn hears_the_call(&mut self) -> bool {
        hears_the_call_through_the_program()
    }
}

pub(super) struct MacCallRoom<Room> {
    room: Room,
}

impl<Room: MeetingRoom> MacCallRoom<Room> {
    pub(super) const fn new(room: Room) -> Self {
        Self { room }
    }
}

impl<Room: MeetingRoom> MacCallRoom<Room> {
    fn start_hearing(&mut self, language: Option<&str>) -> Result<Listening, String> {
        let begun = begin_hearing_the_call(&mut self.room, language);
        begun
            .map(|()| Listening::Started)
            .map_err(|failure| failure.message)
    }
}

impl<Room: MeetingRoom> CallRoom for MacCallRoom<Room> {
    fn begin(&mut self, language: Option<&str>) -> Result<Listening, String> {
        let adopted = hears_the_call(&mut self.room).then_some(Listening::Adopted);
        adopted.map_or_else(|| self.start_hearing(language), Ok)
    }

    fn end(&mut self) -> Result<(), String> {
        end_hearing_the_call(&mut self.room).map_err(|failure| failure.message)
    }

    fn hears_the_call(&mut self) -> bool {
        hears_the_call(&mut self.room)
    }
}
