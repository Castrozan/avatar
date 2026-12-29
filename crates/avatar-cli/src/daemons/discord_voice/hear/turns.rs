use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use avatar_listening::turn_detector::TurnTracker;

use super::who::{Heard, Person, Segment, Utterance};
use crate::daemons::listener::models::TurnJudge;

const PATIENCE: Duration = Duration::from_millis(1500);
const IDLE_WAIT: Duration = Duration::from_secs(3600);

struct Turn {
    who: Person,
    tracker: TurnTracker<TurnJudge>,
    pcm: Vec<u8>,
    start_ms: u64,
    end_ms: u64,
    deadline: Instant,
}

pub(super) struct Judging {
    judge: TurnJudge,
    turns: HashMap<String, Turn>,
    utterances: Sender<Utterance>,
}

impl Judging {
    pub(super) fn new(judge: TurnJudge, utterances: Sender<Utterance>) -> Self {
        Self {
            judge,
            turns: HashMap::new(),
            utterances,
        }
    }

    pub(super) fn run(mut self, heard: &Receiver<Heard>) {
        loop {
            match heard.recv_timeout(self.wait()) {
                Ok(Heard::Segment(segment)) => self.add(segment),
                Ok(Heard::Gone(user)) => self.release(&user),
                Err(RecvTimeoutError::Timeout) => self.release_overdue(),
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let users: Vec<String> = self.turns.keys().cloned().collect();
        users.iter().for_each(|user| self.release(user));
    }

    fn wait(&self) -> Duration {
        let now = Instant::now();
        self.turns
            .values()
            .map(|turn| turn.deadline.saturating_duration_since(now))
            .min()
            .unwrap_or(IDLE_WAIT)
    }

    fn add(&mut self, segment: Segment) {
        let Segment {
            who,
            pcm,
            start_ms,
            end_ms,
        } = segment;
        let judge = self.judge.clone();
        let turn = self.turns.entry(who.user.clone()).or_insert_with(|| Turn {
            who: who.clone(),
            tracker: TurnTracker::new(judge),
            pcm: Vec::new(),
            start_ms,
            end_ms,
            deadline: Instant::now(),
        });
        turn.who = who;
        turn.pcm.extend_from_slice(&pcm);
        turn.end_ms = end_ms;
        turn.deadline = Instant::now() + PATIENCE;
        let finished = turn.tracker.add(&pcm);
        if finished {
            let user = turn.who.user.clone();
            self.release(&user);
        }
    }

    fn release_overdue(&mut self) {
        let now = Instant::now();
        let overdue: Vec<String> = self
            .turns
            .iter()
            .filter(|(_, turn)| turn.deadline <= now)
            .map(|(user, _)| user.clone())
            .collect();
        overdue.iter().for_each(|user| self.release(user));
    }

    fn release(&mut self, user: &str) {
        let Some(turn) = self.turns.remove(user) else {
            return;
        };
        drop(self.utterances.send(Utterance {
            who: turn.who,
            pcm: turn.pcm,
            start_ms: turn.start_ms,
            end_ms: turn.end_ms,
        }));
    }
}
