use avatar_routing::addressing::request::{NOBODY, Turn};
use avatar_routing::names::spoken_names::called_name;

use super::conversation::Heard;
use super::language::{Language, language_of};
use super::utterance::ConversationEntry;
use super::voice::VoiceAddressing;

const HEARD_TURNS: usize = 12;
const CONTEXT_TURNS: usize = 6;
const CONTEXT_DICTATIONS: usize = 4;
const DICTATION_CHARACTERS: usize = 300;
const WINDOW_SECONDS: f64 = 600.0;
const LEAD_SECONDS: f64 = 30.0;
const LONE_LINE_SECONDS: f64 = 120.0;
const CLOCK_SLACK_SECONDS: f64 = 3.0;
const DICTATED_SHARE: f64 = 0.5;
const SIDE_TALK_SECONDS: f64 = 120.0;
const MINUTE_SECONDS: f64 = 60.0;
const HOUR_SECONDS: f64 = 3600.0;
const UNKNOWN_VOICE: &str = "Unknown voice";

#[derive(Clone, Debug, PartialEq)]
pub struct Dictation {
    pub started_at: f64,
    pub ended_at: f64,
    pub app: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeardTurn {
    started_at: f64,
    ended_at: f64,
    speaker: Option<String>,
    to: Option<String>,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecognizedLine {
    speaker: String,
    ended_at: f64,
}

pub(super) fn remember_turn(
    addressing: &mut VoiceAddressing,
    entry: &ConversationEntry,
    heard: &Heard,
) {
    let now = addressing.boundaries.now();
    let turn = HeardTurn {
        started_at: entry.started_at.unwrap_or(now),
        ended_at: entry.ended_at.unwrap_or(now),
        speaker: entry.speaker.clone(),
        to: addressee_of(addressing, heard),
        text: entry.text.clone(),
    };
    if let Some(speaker) = &turn.speaker
        && turn.to.as_deref() != Some(NOBODY)
    {
        addressing.last_recognized = Some(RecognizedLine {
            speaker: speaker.clone(),
            ended_at: turn.ended_at,
        });
    }
    if turn.to.as_deref() != Some(NOBODY) {
        note_other_language_call(addressing, &turn.text, turn.ended_at);
    }
    addressing.recent_turns.push_back(turn);
    if addressing.recent_turns.len() > HEARD_TURNS {
        addressing.recent_turns.pop_front();
    }
}

fn addressee_of(addressing: &VoiceAddressing, heard: &Heard) -> Option<String> {
    match heard {
        Heard::Nobody => Some(NOBODY.to_owned()),
        Heard::Turned(found) => called_name(&found.session.servant),
        Heard::Kept => addressing
            .boundaries
            .addressee()
            .and_then(|holder| called_name(&holder.servant)),
    }
}

pub(super) fn long_unrecognized(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
) -> Option<String> {
    let doubted_after = addressing
        .boundaries
        .confidence_floors()
        .doubts_unrecognized_voice_after?;
    let last = addressing.last_recognized.as_ref()?;
    let line_started = entry
        .started_at
        .unwrap_or_else(|| addressing.boundaries.now());
    let elapsed = line_started - last.ended_at;
    (entry.speaker.is_none() && elapsed > doubted_after).then(|| {
        format!(
            "The last line recognized as {}'s own voice talking to an agent ended {} before this one.",
            last.speaker,
            spoken_duration(elapsed)
        )
    })
}

pub(super) fn likely_side_talk(addressing: &VoiceAddressing, entry: &ConversationEntry) -> bool {
    switched_language(addressing, entry).is_some()
        || (language_of(&entry.text).is_none() && follows_side_talk(addressing, entry))
}

pub(super) fn switched_without_a_call(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
) -> bool {
    let line_started = entry
        .started_at
        .unwrap_or_else(|| addressing.boundaries.now());
    let continues_a_call = || {
        addressing
            .other_language_called_at
            .is_some_and(|called_at| line_started - called_at < SIDE_TALK_SECONDS)
    };
    switched_language(addressing, entry).is_some() && !continues_a_call()
}

pub(super) fn note_other_language_call(addressing: &mut VoiceAddressing, text: &str, ended_at: f64) {
    if other_language(addressing, text).is_some() {
        addressing.other_language_called_at = Some(ended_at);
    }
}

pub(super) fn follows_talk_to_others(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
) -> bool {
    let line_started = entry
        .started_at
        .unwrap_or_else(|| addressing.boundaries.now());
    let judged_here = addressing
        .boundaries
        .confidence_floors()
        .doubts_unrecognized_voice_after
        .is_some();
    judged_here
        && addressing.recent_turns.iter().any(|turn| {
            turn.to.as_deref() == Some(NOBODY)
                && line_started - turn.ended_at < SIDE_TALK_SECONDS
        })
}

fn follows_side_talk(addressing: &VoiceAddressing, entry: &ConversationEntry) -> bool {
    let line_started = entry
        .started_at
        .unwrap_or_else(|| addressing.boundaries.now());
    addressing.recent_turns.iter().any(|turn| {
        turn.to.as_deref() == Some(NOBODY)
            && line_started - turn.ended_at < SIDE_TALK_SECONDS
            && other_language(addressing, &turn.text).is_some()
    })
}

pub(super) fn switched_language(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
) -> Option<String> {
    let (usual, spoken) = other_language(addressing, &entry.text)?;
    Some(format!(
        "The person talks to agents in {}, and this line is in {}.",
        usual.name(),
        spoken.name()
    ))
}

fn other_language(addressing: &VoiceAddressing, text: &str) -> Option<(Language, Language)> {
    addressing
        .boundaries
        .confidence_floors()
        .doubts_unrecognized_voice_after?;
    let usual = addressing.agent_language?;
    let spoken = language_of(text)?;
    (spoken != usual).then_some((usual, spoken))
}

fn spoken_duration(seconds: f64) -> String {
    if seconds < 2.0 * MINUTE_SECONDS {
        format!("{seconds:.0} seconds")
    } else if seconds < 2.0 * HOUR_SECONDS {
        format!("{:.0} minutes", seconds / MINUTE_SECONDS)
    } else {
        format!("{:.0} hours", seconds / HOUR_SECONDS)
    }
}

pub(super) fn turns_before(addressing: &VoiceAddressing, entry: &ConversationEntry) -> Vec<Turn> {
    let line_started = entry
        .started_at
        .unwrap_or_else(|| addressing.boundaries.now());
    let opened = line_started - WINDOW_SECONDS;
    let dictations = addressing.boundaries.dictations(opened, line_started);
    let spoken: Vec<&HeardTurn> = addressing
        .recent_turns
        .iter()
        .filter(|turn| turn.started_at > opened && !was_dictated(turn, &dictations))
        .collect();
    let spoken = last(&spoken, CONTEXT_TURNS);
    let since = spoken.first().map_or(line_started - LONE_LINE_SECONDS, |turn| {
        turn.started_at - LEAD_SECONDS
    });
    let dictated: Vec<&Dictation> = dictations
        .iter()
        .filter(|dictation| dictation.ended_at > since)
        .collect();
    let mut timed: Vec<(f64, Turn)> = spoken
        .iter()
        .map(|turn| (turn.started_at, spoken_turn(turn)))
        .chain(
            last(&dictated, CONTEXT_DICTATIONS)
                .iter()
                .map(|dictation| (dictation.ended_at, dictated_turn(dictation))),
        )
        .collect();
    timed.sort_by(|one, other| one.0.total_cmp(&other.0));
    timed.into_iter().map(|(_, turn)| turn).collect()
}

fn last<T>(items: &[T], count: usize) -> &[T] {
    &items[items.len().saturating_sub(count)..]
}

fn spoken_turn(turn: &HeardTurn) -> Turn {
    let speaker = turn.speaker.as_deref().unwrap_or(UNKNOWN_VOICE);
    Turn {
        speaker: Some(match &turn.to {
            Some(to) => format!("{speaker} to {to}"),
            None => speaker.to_owned(),
        }),
        text: turn.text.clone(),
    }
}

fn dictated_turn(dictation: &Dictation) -> Turn {
    Turn {
        speaker: Some(format!("Dictated into {}", dictation.app)),
        text: dictation.text.chars().take(DICTATION_CHARACTERS).collect(),
    }
}

fn was_dictated(turn: &HeardTurn, dictations: &[Dictation]) -> bool {
    let mut dictated: Vec<String> = dictations
        .iter()
        .filter(|dictation| {
            dictation.started_at - CLOCK_SLACK_SECONDS <= turn.ended_at
                && turn.started_at <= dictation.ended_at + CLOCK_SLACK_SECONDS
        })
        .flat_map(|dictation| words(&dictation.text))
        .collect();
    let spoken = words(&turn.text);
    let shared = spoken
        .iter()
        .filter(|word| {
            dictated
                .iter()
                .position(|candidate| candidate == *word)
                .map(|found| dictated.swap_remove(found))
                .is_some()
        })
        .count();
    count(shared) > DICTATED_SHARE * count(spoken.len())
}

fn count(items: usize) -> f64 {
    f64::from(u32::try_from(items).unwrap_or(u32::MAX))
}

fn words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}
