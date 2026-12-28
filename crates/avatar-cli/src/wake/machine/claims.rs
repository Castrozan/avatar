use avatar_adapters::clock::wall_seconds;
use avatar_adapters::process::run_captured;
use avatar_floor::claim::{Conversation, Listening, RoomQuery, Site, parse_room_answer};
use avatar_routing::names::session::Session;
use std::io;
use std::thread;
use std::time::Duration;

use super::Machine;
use super::capture::LocalCapture;
use super::commands::{exit_status, on_host};

const ROOM_QUERY_SECONDS: u64 = 5;
const PEER_CLAIM_SECONDS: u64 = 20;
const PEER_HEAD_START: Duration = Duration::from_secs(1);

pub(crate) struct LocalListening<'capture>(pub(crate) &'capture dyn LocalCapture);

impl Listening for LocalListening<'_> {
    fn listening(&self) -> bool {
        self.0.listening()
    }
}

pub(crate) struct Rooms {
    answering: Vec<String>,
}

fn room_answer(room: &str) -> Option<String> {
    let command = on_host(Some(room), &["avatar", "wake", "--conversation"]);
    let timeout = Duration::from_secs(ROOM_QUERY_SECONDS);
    let captured = run_captured(&command, &[], timeout).ok()?;
    captured
        .succeeded()
        .then(|| String::from_utf8_lossy(&captured.stdout).into_owned())
}

impl RoomQuery for Rooms {
    fn conversation_in_room(&self, room: &str) -> Result<Option<Conversation>, String> {
        if !self.answering.iter().any(|host| host == room) {
            return Ok(None);
        }
        room_answer(room).map_or(Ok(None), |answer| parse_room_answer(room, &answer))
    }
}

pub(crate) fn with_site<Found>(
    machine: &Machine,
    (host, answering): (&str, Vec<String>),
    use_site: impl FnOnce(&Site<'_>) -> io::Result<Found>,
) -> io::Result<Found> {
    let listening = LocalListening(machine.capture());
    let rooms = Rooms { answering };
    use_site(&Site::new(machine.directory(), host, &listening, &rooms))
}

pub(crate) fn claim_here(
    machine: &Machine,
    answering: Vec<String>,
    (host, pane, room): (&str, &str, &str),
) -> io::Result<bool> {
    with_site(machine, (host, answering), |site| {
        avatar_floor::claim::claim(site, pane, room, wall_seconds())
    })
}

pub(super) fn claimed_at_servant_machine(session: &Session, room: &str, heard_within: f64) -> bool {
    thread::sleep(PEER_HEAD_START);
    let heard_within = format!("{heard_within:.1}");
    let words = [
        "avatar",
        "wake",
        "--claim",
        &session.pane,
        "--room",
        room,
        "--heard-within",
        &heard_within,
    ];
    let command = on_host(session.host.as_deref(), &words);
    exit_status(&command, PEER_CLAIM_SECONDS).is_ok_and(|code| code == 0)
}

pub(super) fn claimed_here(machine: &Machine, session: &Session, room: &str) -> bool {
    let claim = (room, session.pane.as_str(), room);
    claim_here(machine, machine.peers.answering_hosts(), claim).unwrap_or(false)
}
