use avatar_floor::addressee::Addressee;
use avatar_floor::quiet::Seat;
use avatar_routing::addressing::decision::{Route, Verdict};
use avatar_routing::hearing::wake_phrase::WakeMatch;
use avatar_routing::names::session::Session;

use super::context::{
    follows_talk_to_others, likely_side_talk, long_unrecognized, remember_turn, switched_language,
    switched_without_a_call, turns_before,
};
use super::decide::{chosen, decided};
use super::utterance::{ConversationEntry, Phase, Utterance, by_called_name, unheld};
use super::voice::VoiceAddressing;
use super::wake::{greeted_in_conversation, live_sessions_named};

const SHORT_REPLY_WORDS: usize = 4;
const SIDE_TALK_FLOOR: f64 = 0.6;
const SHARED_WORD_LETTERS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Turned(WakeMatch),
    Kept,
    Nobody,
}

impl Heard {
    fn turned_or_kept(found: Option<WakeMatch>) -> Self {
        found.map_or(Self::Kept, Self::Turned)
    }
}

pub(super) fn conversation_match(
    addressing: &mut VoiceAddressing,
    entry: &ConversationEntry,
) -> Heard {
    if !entry.from_the_microphone() {
        let holder_of = || addressing.boundaries.addressee();
        return Heard::turned_or_kept(greeted_in_conversation(
            addressing,
            &entry.text,
            &holder_of,
        ));
    }
    let named = live_sessions_named(addressing, &entry.text);
    let heard = judged(addressing, entry, &named);
    remember_turn(addressing, entry, &heard);
    heard
}

fn judged(addressing: &VoiceAddressing, entry: &ConversationEntry, named: &[Session]) -> Heard {
    let holder = addressing.boundaries.addressee();
    if named.is_empty()
        && addressing.boundaries.open_seat() != Some(Seat::Discord)
        && switched_without_a_call(addressing, entry)
    {
        addressing
            .boundaries
            .report_text("Ignored a line in another language that named no agent");
        return Heard::Nobody;
    }
    let candidates = by_called_name(&unheld(named, holder.as_ref()));
    if candidates.is_empty() && !entry.signals.is_doubtful() && continues_the_holder(addressing, entry) {
        return Heard::Kept;
    }
    if !candidates.is_empty() && addressing.boundaries.open_seat() == Some(Seat::Discord) {
        return Heard::turned_or_kept(discord_greeting(addressing, entry, holder.as_ref()));
    }
    let utterance = conversation_utterance(addressing, entry, holder);
    if utterance.holder.is_none() && candidates.is_empty() {
        return undecided(addressing, entry, &utterance);
    }
    match decided(addressing, &utterance, &candidates) {
        None => undecided(addressing, entry, &utterance),
        Some(verdict) => routed(addressing, entry, &verdict, &candidates),
    }
}

fn words_of(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn continues_the_holder(addressing: &VoiceAddressing, entry: &ConversationEntry) -> bool {
    if likely_side_talk(addressing, entry) {
        return false;
    }
    let words = words_of(&entry.text);
    if words.len() <= SHORT_REPLY_WORDS {
        return long_unrecognized(addressing, entry).is_none()
            && !follows_talk_to_others(addressing, entry);
    }
    let said = words_of(&addressing.holder_words);
    words
        .iter()
        .any(|word| word.chars().count() >= SHARED_WORD_LETTERS && said.contains(word))
}

fn discord_greeting(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
    holder: Option<&Addressee>,
) -> Option<WakeMatch> {
    let holder_of = || holder.cloned();
    greeted_in_conversation(addressing, &entry.text, &holder_of)
}

fn conversation_utterance(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
    holder: Option<Addressee>,
) -> Utterance {
    Utterance {
        phase: Phase::Conversation,
        text: entry.text.clone(),
        sequence: entry.sequence,
        holder,
        context: turns_before(addressing, entry),
        observations: entry
            .signals
            .observations
            .iter()
            .cloned()
            .chain(long_unrecognized(addressing, entry))
            .chain(switched_language(addressing, entry))
            .collect(),
        wake_floor: addressing.boundaries.confidence_floors().conversation,
    }
}

fn undecided(addressing: &VoiceAddressing, entry: &ConversationEntry, utterance: &Utterance) -> Heard {
    if entry.signals.pushed_to_talk {
        return Heard::Nobody;
    }
    let holder_of = || utterance.holder.clone();
    Heard::turned_or_kept(greeted_in_conversation(
        addressing,
        &utterance.text,
        &holder_of,
    ))
}

fn routed(
    addressing: &VoiceAddressing,
    entry: &ConversationEntry,
    verdict: &Verdict,
    candidates: &[(String, Session)],
) -> Heard {
    match verdict.route {
        Route::Nobody if is_sure(addressing, entry, verdict) || entry.signals.pushed_to_talk => Heard::Nobody,
        Route::Candidate => Heard::turned_or_kept(chosen(addressing, verdict, candidates, &entry.text)),
        Route::Nobody | Route::Keep => Heard::Kept,
    }
}

fn is_sure(addressing: &VoiceAddressing, entry: &ConversationEntry, verdict: &Verdict) -> bool {
    let floor = if likely_side_talk(addressing, entry) {
        SIDE_TALK_FLOOR
    } else {
        addressing.boundaries.confidence_floors().conversation
    };
    verdict
        .confidence
        .is_some_and(|confidence| confidence >= floor)
}
