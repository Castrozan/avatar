use std::path::PathBuf;

use avatar_discord::client::{Starting, join};
use avatar_discord::control::{Outcome, Refusal};

use super::support::{Bridge, Checked, Scratch, bridge, request_received};

const JOINED: &[u8] = b"{\"error\":null}\n";
const REFUSED: &[u8] = b"{\"error\":\"voice_connection_failed\"}\n";

struct SlowStart {
    socket: PathBuf,
    ready_after_sleeps: usize,
    starts: usize,
    sleeps: usize,
    seconds: f64,
    running: Option<Bridge>,
}

impl SlowStart {
    fn new(socket: PathBuf, ready_after_sleeps: usize) -> Self {
        Self {
            socket,
            ready_after_sleeps,
            starts: 0,
            sleeps: 0,
            seconds: 0.0,
            running: None,
        }
    }
}

impl Starting for SlowStart {
    fn start_the_bridge(&mut self) {
        self.starts += 1;
    }

    fn monotonic(&mut self) -> f64 {
        self.seconds
    }

    fn sleep(&mut self, seconds: f64) {
        self.seconds += seconds;
        self.sleeps += 1;
        let ready = self.sleeps == self.ready_after_sleeps;
        self.running = self
            .running
            .take()
            .or_else(|| ready.then(|| bridge(&self.socket, JOINED).ok())?);
    }
}

#[test]
fn a_running_bridge_is_asked_without_being_started() -> Checked {
    let scratch = Scratch::new()?;
    let running = bridge(&scratch.socket(), REFUSED)?;
    let mut starting = SlowStart::new(scratch.socket(), usize::MAX);
    let refused = Outcome::refused(Refusal::VoiceConnectionFailed);
    assert_eq!(join(&scratch.socket(), &mut starting), refused);
    assert_eq!((starting.starts, starting.sleeps), (0, 0));
    assert_eq!(request_received(running)?, "{\"command\":\"join\"}\n");
    Ok(())
}

#[test]
fn a_stopped_bridge_is_started_on_every_attempt_until_it_answers() -> Checked {
    let scratch = Scratch::new()?;
    let mut starting = SlowStart::new(scratch.socket(), 3);
    assert_eq!(join(&scratch.socket(), &mut starting), Outcome::DONE);
    assert_eq!((starting.starts, starting.sleeps), (4, 3));
    let running = starting.running.take().ok_or("the bridge never started")?;
    assert_eq!(request_received(running)?, "{\"command\":\"join\"}\n");
    Ok(())
}

#[test]
fn a_bridge_that_never_starts_is_given_up_on_after_thirty_seconds() -> Checked {
    let scratch = Scratch::new()?;
    let mut starting = SlowStart::new(scratch.socket(), usize::MAX);
    let refused = Outcome::refused(Refusal::BridgeDidNotStart);
    assert_eq!(join(&scratch.socket(), &mut starting), refused);
    assert_eq!(starting.starts, starting.sleeps + 1);
    assert!((30.0..30.6).contains(&starting.seconds));
    Ok(())
}
