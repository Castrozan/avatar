use super::VOICE_TAG;
use super::label::tag_of;
use super::utterance::{HeardLine, next_utterance};
use super::watch::ListeningWatch;
use crate::talk::cli::arguments::{AskArguments, WaitArguments};
use crate::talk::failure::TalkFailure;
use crate::talk::ports::Boundaries;
use crate::talk::speech::{
    CompletedSpeech, mark_spoken, print_completed, speech_argv, spoken_in_turn,
};
use crate::talk::state::channel::{join_channel, member_of};

const UNKNOWN_SPEAKER_TAG: &str = " [unknown speaker]";
const FOLLOW_SLICE_SECONDS: f64 = 30.0;

pub fn acquire_listening(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    let member = member_of(boundary);
    boundary.acquire(&member)?;
    join_channel(boundary).inspect_err(|_| boundary.release())
}

fn with_consumer<Boundary: Boundaries>(
    boundary: &mut Boundary,
    body: impl FnOnce(&mut Boundary) -> Result<(), TalkFailure>,
) -> Result<(), TalkFailure> {
    acquire_listening(boundary)?;
    let result = body(boundary);
    boundary.release();
    result
}

fn voice_line(line: &HeardLine) -> String {
    let speaker = if line.stranger {
        UNKNOWN_SPEAKER_TAG
    } else {
        ""
    };
    format!(
        "{VOICE_TAG}{speaker} {} {}\n",
        tag_of(&line.addressee),
        line.text
    )
}

fn print_next_utterance(
    boundary: &mut impl Boundaries,
    wait_seconds: f64,
    watch: &mut ListeningWatch,
) -> Result<(), TalkFailure> {
    if let Some(line) = next_utterance(boundary, wait_seconds, watch)? {
        boundary.print_out(&voice_line(&line));
    }
    Ok(())
}

pub fn hear(boundary: &mut impl Boundaries, hearing: &WaitArguments) -> Result<(), TalkFailure> {
    with_consumer(boundary, |locked| {
        print_next_utterance(locked, hearing.wait, &mut ListeningWatch::new())
    })
}

pub fn listen_after(
    boundary: &mut impl Boundaries,
    completed: &CompletedSpeech,
    wait_seconds: f64,
) -> Result<(), TalkFailure> {
    completed.check()?;
    if completed.withheld.is_some() {
        print_completed(boundary, completed);
    }
    print_next_utterance(boundary, wait_seconds, &mut ListeningWatch::new())
}

pub fn ask(boundary: &mut impl Boundaries, asking: &AskArguments) -> Result<(), TalkFailure> {
    with_consumer(boundary, |locked| {
        mark_spoken(locked);
        let argv = speech_argv(locked, &asking.speech)?;
        let completed = spoken_in_turn(locked, argv)?;
        listen_after(locked, &completed, asking.wait.wait)
    })
}

fn follow_until_failure(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    let mut watch = ListeningWatch::new();
    loop {
        print_next_utterance(boundary, FOLLOW_SLICE_SECONDS, &mut watch)?;
    }
}

pub fn follow(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    with_consumer(boundary, follow_until_failure)
}
