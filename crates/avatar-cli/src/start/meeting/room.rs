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
const CLOUD_LISTENER_RUNNING: &str =
    "a listener that uses ElevenLabs is already running; stop it before a local-only meeting";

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

fn running_meeting_listener() -> Option<Value> {
    let status = listen(&["status"]).ok()?;
    let report: Value = serde_json::from_slice(&status.stdout).unwrap_or_default();
    (report["listening"] == true && report["purpose"] == MEETING_PURPOSE).then_some(report)
}

fn adopted(listens_locally: bool, local_only: bool) -> Result<Listening, String> {
    if local_only && !listens_locally {
        return Err(CLOUD_LISTENER_RUNNING.to_owned());
    }
    Ok(Listening::Adopted)
}

fn start_listening(language: Option<&str>, local_only: bool) -> Result<Listening, String> {
    let mut arguments = vec!["start"];
    arguments.extend(language.iter().flat_map(|code| ["--language", code]));
    arguments.extend(local_only.then_some("--local-only"));
    listen(&arguments).map(|_| Listening::Started)
}

fn start_hearing(
    room: &mut impl MeetingRoom,
    language: Option<&str>,
    local_only: bool,
) -> Result<Listening, String> {
    begin_hearing_the_call(room, language, local_only)
        .map(|()| Listening::Started)
        .map_err(|failure| failure.message)
}

impl CallRoom for ListenProgramRoom {
    fn begin(&mut self, language: Option<&str>, local_only: bool) -> Result<Listening, String> {
        running_meeting_listener().map_or_else(
            || start_listening(language, local_only),
            |report| adopted(report["local_only"] == true, local_only),
        )
    }

    fn end(&mut self) -> Result<(), String> {
        listen(&["stop"]).map(|_| ())
    }

    fn hears_the_call(&mut self) -> bool {
        running_meeting_listener().is_some()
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

impl<Room: MeetingRoom> CallRoom for MacCallRoom<Room> {
    fn begin(&mut self, language: Option<&str>, local_only: bool) -> Result<Listening, String> {
        let joined = hears_the_call(&mut self.room).then(|| self.room.listens_locally());
        joined.map_or_else(
            || start_hearing(&mut self.room, language, local_only),
            |listens_locally| adopted(listens_locally, local_only),
        )
    }

    fn end(&mut self) -> Result<(), String> {
        end_hearing_the_call(&mut self.room).map_err(|failure| failure.message)
    }

    fn hears_the_call(&mut self) -> bool {
        hears_the_call(&mut self.room)
    }
}
