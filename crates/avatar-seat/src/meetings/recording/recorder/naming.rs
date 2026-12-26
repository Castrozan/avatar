use std::collections::BTreeMap;

use avatar_transcript::archive::line::SpeakerSource;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice, VoiceKind};

use super::Recorder;
use super::utterances::speaker_of;

pub(super) type Name = (String, SpeakerSource);
type NamesByVoice = BTreeMap<String, String>;

fn enrolled(voice: &Voice) -> Option<Name> {
    let known = voice.kind == VoiceKind::Enrolled;
    known.then(|| (voice.label.clone(), SpeakerSource::Voice))
}

fn learned(voice: &Voice, names: &NamesByVoice) -> Name {
    let name = names.get(&voice.label).cloned();
    let known = name.map(|name| (name, SpeakerSource::CaptionsByVoice));
    known.unwrap_or_else(|| (voice.label.clone(), SpeakerSource::VoiceLabel))
}

fn sole_leader(times_named: BTreeMap<String, usize>) -> Option<String> {
    let most = times_named.values().copied().max()?;
    let mut leaders = times_named.into_iter().filter(|(_, times)| *times == most);
    let (leader, _) = leaders.next()?;
    leaders.next().is_none().then_some(leader)
}

fn times_named(
    turns: &[HeardUtterance],
    captioned: &[Option<String>],
) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut times: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let voices = turns.iter().map(|turn| turn.voice.as_ref());
    let pairs = voices
        .zip(captioned)
        .filter_map(|(voice, name)| voice.zip(name.as_ref()));
    for (voice, name) in pairs {
        let counts = times.entry(voice.label.clone()).or_default();
        *counts.entry(name.clone()).or_default() += 1;
    }
    times
}

fn names_by_voice(turns: &[HeardUtterance], captioned: &[Option<String>]) -> NamesByVoice {
    let voices = times_named(turns, captioned).into_iter();
    voices
        .filter_map(|(label, names)| sole_leader(names).map(|name| (label, name)))
        .collect()
}

fn name_of(voice: Option<&Voice>, captioned: Option<String>, names: &NamesByVoice) -> Option<Name> {
    let captioned = captioned.map(|name| (name, SpeakerSource::Captions));
    let by_voice = || voice.map(|voice| learned(voice, names));
    voice.and_then(enrolled).or(captioned).or_else(by_voice)
}

pub(super) fn names_of(recorder: &Recorder, turns: &[HeardUtterance]) -> Vec<Option<Name>> {
    let captioned = turns.iter().map(|turn| speaker_of(recorder, turn));
    let captioned: Vec<Option<String>> = captioned.collect();
    let names = names_by_voice(turns, &captioned);
    let pairs = turns.iter().zip(captioned);
    pairs
        .map(|(turn, captioned)| name_of(turn.voice.as_ref(), captioned, &names))
        .collect()
}
