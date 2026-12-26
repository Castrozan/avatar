use std::collections::BTreeMap;
use std::fs::File;
use std::io;

use avatar_adapters::archive::recordings::{create_recording, recordings_directory};
use avatar_listening::conversation_state::ListenerPurpose;
use avatar_listening::listener::capture::AudioShelf;
use avatar_listening::listener::daemon::{ListenerConfiguration, wall_seconds_now};
use avatar_listening::listener::session::purpose_name;

#[derive(Clone)]
pub(super) struct MeetingAudio {
    source_of_device: BTreeMap<String, String>,
}

impl MeetingAudio {
    pub(super) fn of(configuration: &ListenerConfiguration) -> Option<Self> {
        let meeting = purpose_name(ListenerPurpose::Meeting);
        let sources = configuration.sources.iter();
        (configuration.purpose.as_deref() == Some(meeting)).then(|| Self {
            source_of_device: sources
                .map(|(source, device)| (device.clone(), source.clone()))
                .collect(),
        })
    }
}

impl AudioShelf for MeetingAudio {
    fn open(&self, device: &str) -> io::Result<File> {
        let source = self
            .source_of_device
            .get(device)
            .ok_or(io::ErrorKind::NotFound)?;
        create_recording(&recordings_directory(), source, wall_seconds_now())
    }
}
