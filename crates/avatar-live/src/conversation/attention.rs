use crate::boundaries::{Console, NameHearing};
use crate::events::{Audio, LiveEvent, TaskRequest};
use crate::session::RATE;

pub const FOLLOW_UP_SECONDS: f64 = 15.0;
pub const NOT_HANDED_OVER: &str = "That request was not handed to the agent, because the line that asked for it did not call the agent by name. Hand it over again when it is asked again by name.";
const BYTES_PER_SAMPLE: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply {
    Called,
    FollowUp,
    Withheld,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Admission {
    Admitted(LiveEvent),
    Withheld,
    Declined(TaskRequest),
}

pub struct Attention<Names: NameHearing, Screen: Console> {
    names: Names,
    screen: Screen,
    reply: Reply,
    spoken_until: f64,
}

fn seconds_of(audio: &Audio) -> f64 {
    let bytes = u32::try_from(audio.pcm.len()).unwrap_or(u32::MAX);
    f64::from(bytes) / f64::from(BYTES_PER_SAMPLE * RATE)
}

fn reply_to(named: bool, within_the_follow_up_window: bool) -> Reply {
    match (named, within_the_follow_up_window) {
        (true, _) => Reply::Called,
        (false, true) => Reply::FollowUp,
        (false, false) => Reply::Withheld,
    }
}

impl<Names: NameHearing, Screen: Console> Attention<Names, Screen> {
    pub fn new(names: Names, screen: Screen) -> Self {
        Self {
            names,
            screen,
            reply: Reply::Withheld,
            spoken_until: f64::NEG_INFINITY,
        }
    }

    pub fn admit(&mut self, event: LiveEvent, now: f64) -> Admission {
        match event {
            LiveEvent::UserSaid(line) => Admission::Admitted(self.hear(line, now)),
            LiveEvent::Audio(audio) => self.voiced(audio, now),
            LiveEvent::AssistantSaid(words) => self.worded(words),
            LiveEvent::TaskRequested(task) => self.requested(task),
            LiveEvent::Interrupted => Admission::Admitted(self.cut_short(now)),
            failed @ LiveEvent::Failed(_) => Admission::Admitted(failed),
        }
    }

    pub fn expect_an_answer(&mut self, now: f64) {
        self.reply = Reply::Called;
        self.spoken_until = self.spoken_until.max(now);
    }

    fn cut_short(&mut self, now: f64) -> LiveEvent {
        self.spoken_until = self.spoken_until.min(now);
        LiveEvent::Interrupted
    }

    fn hear(&mut self, line: String, now: f64) -> LiveEvent {
        let named = self.names.hears_the_holder(&line);
        self.spoken_until = self.spoken_until.min(now);
        self.reply = reply_to(named, now <= self.spoken_until + FOLLOW_UP_SECONDS);
        named.then(|| self.spoken_until = now);
        LiveEvent::UserSaid(line)
    }

    fn voiced(&mut self, audio: Audio, now: f64) -> Admission {
        let ends = self.spoken_until.max(now) + seconds_of(&audio);
        (self.reply == Reply::Called).then(|| self.spoken_until = ends);
        match self.reply {
            Reply::Withheld => Admission::Withheld,
            _ => Admission::Admitted(LiveEvent::Audio(audio)),
        }
    }

    fn worded(&mut self, words: String) -> Admission {
        match self.reply {
            Reply::Withheld => self.withhold(&format!("withheld: {words}")),
            _ => Admission::Admitted(LiveEvent::AssistantSaid(words)),
        }
    }

    fn withhold(&mut self, notice: &str) -> Admission {
        self.screen.print(notice);
        Admission::Withheld
    }

    fn requested(&mut self, task: TaskRequest) -> Admission {
        match self.reply {
            Reply::Withheld => self.decline(task),
            _ => Admission::Admitted(LiveEvent::TaskRequested(task)),
        }
    }

    fn decline(&mut self, task: TaskRequest) -> Admission {
        self.screen
            .print(&format!("withheld task: {}", task.request));
        Admission::Declined(task)
    }
}
