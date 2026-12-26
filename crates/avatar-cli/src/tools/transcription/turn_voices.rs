use std::io;

use avatar_adapters::archive::recordings::{recordings_between, recordings_directory};
use avatar_listening::listener::daemon::voice_of;
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_listening::listener::speaker_identity::SpeakerIdentification;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice};

use crate::daemons::listener::{StandardErrorNotes, identifier_for};
use crate::support::configuration::Configuration;

pub(crate) struct TurnVoices(Box<dyn SpeakerIdentification>);

fn sound_of(turn: &HeardUtterance) -> io::Result<Vec<u8>> {
    let (since, until) = (turn.started_at, turn.ended_at);
    let recordings = recordings_between(&recordings_directory(), since, until)?;
    let mut same_source = recordings
        .iter()
        .filter(|found| found.source == turn.source);
    let sound = same_source
        .next()
        .map(|found| found.sound_between(since, until));
    sound.transpose().map(Option::unwrap_or_default)
}

impl TurnVoices {
    pub(crate) fn new(configuration: &Configuration) -> Self {
        Self(identifier_for(true, &configuration.asset_locations()))
    }

    pub(super) fn voice_in(&mut self, turn: &HeardUtterance) -> Option<Voice> {
        let notes = &mut StandardErrorNotes;
        let unread = |failure| notes.note(&format!("Could not read a saved voice: {failure}"));
        let sound = sound_of(turn).map_err(unread).ok()?;
        voice_of(&self.0.identify(&sound, &mut StandardErrorNotes))
    }
}
