use super::script::{Written, written_fields};
use super::world::Outcome;
use avatar_transcript::archive::ports::Attribution;
use serde_json::Value;

impl Outcome {
    pub(super) fn event_names(&self) -> Vec<String> {
        let events = self.announcer.events.iter();
        let names = events.map(|event| event["meeting"].as_str());
        names
            .map(|name| name.unwrap_or_default().to_owned())
            .collect()
    }

    pub(super) fn ended_event(&self) -> Value {
        let mut events = self.announcer.events.iter().rev();
        let ended = events.find(|event| event["meeting"] == "ended");
        ended.cloned().unwrap_or_default()
    }

    pub(super) fn written(&self) -> Vec<Written> {
        let written = self.archive.attributions.borrow();
        written
            .iter()
            .map(|(attribution, _)| written_fields(attribution))
            .collect()
    }

    pub(super) fn written_at(&self) -> Vec<(i64, f64)> {
        let written = self.archive.attributions.borrow();
        let when = |(attribution, time): &(Attribution, f64)| (attribution.utterance_id, *time);
        written.iter().map(when).collect()
    }

    pub(super) fn trace(&self) -> Vec<String> {
        self.announcer.trace.borrow().clone()
    }

    pub(super) fn applications_recorded(&self) -> usize {
        let trace = self.announcer.trace.borrow();
        trace
            .iter()
            .filter(|step| step.starts_with("application"))
            .count()
    }

    pub(super) fn announced(&self, name: &str) -> usize {
        let events = self.announcer.events.iter();
        events.filter(|event| event["meeting"] == name).count()
    }
}
