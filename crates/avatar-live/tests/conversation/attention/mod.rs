mod window;

use avatar_live::boundaries::NameHearing;
use avatar_live::conversation::{Admission, Attention};
use avatar_live::events::{Audio, LiveEvent, TaskRequest};
use proptest::prelude::*;

use super::fakes::{Recorder, Screen};

const HOLDER: &str = "Okita";
const BYTES_PER_SECOND: usize = 48000;
const CHATTER: &str = "[a-z ]{1,24}";

struct SaysTheHolder;

impl NameHearing for SaysTheHolder {
    fn hears_the_holder(&mut self, line: &str) -> bool {
        line.contains(HOLDER)
    }
}

type Subject = Attention<SaysTheHolder, Screen>;

fn subject(recorder: &Recorder) -> Subject {
    Attention::new(SaysTheHolder, Screen(recorder.clone()))
}

fn said(line: &str) -> LiveEvent {
    LiveEvent::UserSaid(line.to_owned())
}

fn named(line: &str) -> LiveEvent {
    said(&format!("{HOLDER}, {line}"))
}

fn speech(seconds: u16) -> LiveEvent {
    let pcm = vec![0; usize::from(seconds) * BYTES_PER_SECOND];
    LiveEvent::Audio(Audio { pcm })
}

fn words() -> LiveEvent {
    LiveEvent::AssistantSaid("an answer".to_owned())
}

fn request() -> TaskRequest {
    TaskRequest {
        task_id: "task-1".to_owned(),
        request: "check the build".to_owned(),
    }
}

fn task() -> LiveEvent {
    LiveEvent::TaskRequested(request())
}

fn reply() -> [LiveEvent; 3] {
    [speech(1), words(), task()]
}

fn admits_a_reply(subject: &mut Subject, now: f64) -> bool {
    let mut reply = reply().into_iter();
    reply.all(|event| subject.admit(event.clone(), now) == Admission::Admitted(event))
}

fn withholds_a_reply(subject: &mut Subject, now: f64) -> bool {
    let declined = Admission::Declined(request());
    reply().map(|event| subject.admit(event, now))
        == [Admission::Withheld, Admission::Withheld, declined]
}

fn passes_the_line_and_withholds_its_reply(subject: &mut Subject, line: &str, now: f64) -> bool {
    subject.admit(said(line), now) == Admission::Admitted(said(line))
        && withholds_a_reply(subject, now)
}

fn after_chatter(lines: &[String], now: f64) -> Subject {
    let mut subject = subject(&Recorder::default());
    for line in lines {
        subject.admit(said(line), now);
    }
    subject
}

proptest! {
    #[test]
    fn no_reply_reaches_the_call_until_a_line_names_the_holder(
        lines in prop::collection::vec(CHATTER, 1..8), start in 0.0..3600.0f64
    ) {
        let mut subject = subject(&Recorder::default());
        let mut lines = lines.iter();
        prop_assert!(lines.all(|line| passes_the_line_and_withholds_its_reply(&mut subject, line, start)));
    }

    #[test]
    fn the_reply_to_a_line_that_names_the_holder_is_admitted_whole(
        lines in prop::collection::vec(CHATTER, 0..8), line in CHATTER, start in 0.0..3600.0f64
    ) {
        let mut subject = after_chatter(&lines, start);
        prop_assert_eq!(subject.admit(named(&line), start), Admission::Admitted(named(&line)));
        prop_assert!(admits_a_reply(&mut subject, start));
    }

    #[test]
    fn an_agent_answer_is_admitted_whatever_the_call_was_saying(
        lines in prop::collection::vec(CHATTER, 0..8), start in 0.0..3600.0f64
    ) {
        let mut subject = after_chatter(&lines, start);
        subject.expect_an_answer(start);
        prop_assert!(admits_a_reply(&mut subject, start));
    }
}

#[test]
fn what_is_withheld_is_printed() {
    let recorder = Recorder::default();
    let mut subject = subject(&recorder);
    subject.admit(words(), 0.0);
    subject.admit(task(), 0.0);
    let printed = ["withheld: an answer", "withheld task: check the build"];
    assert_eq!(*recorder.printed.borrow(), printed);
}
