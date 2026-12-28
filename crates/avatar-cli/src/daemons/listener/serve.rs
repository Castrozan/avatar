use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use avatar_listening::listener::capture::StopFlag;
use avatar_listening::listener::daemon::{
    DaemonRequest, ListenerConfiguration, RecorderParts, SystemTiming, TranscriptRecorder,
    read_configuration, run_daemon, stop_on_sigterm,
};
use avatar_listening::listener::session::{
    CONFIGURATION_FILE, EMBEDDINGS_FILE, SPEECH_IN_PROGRESS_MARKER, TRANSCRIPT_FILE,
};
use avatar_listening::listener::speaker_identity::SpeakerIdentification;
use avatar_transcript::pending::PendingSpeech;
use avatar_transcript::pending::speech_marker_file::FileSpeechMarker;
use avatar_transcription::ReqwestSender;
use tokio::runtime::{Builder, Handle};

use super::attention::{RoomEars, note_unmet_choice, room_ears};
use super::identity::{identifier_for, voice_profiles};
use super::kit::ProductionKit;
use super::notes::StandardErrorNotes;
use super::transcriber::CloudFirstTranscriber;
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use crate::wake::archive::OnDemandArchive;

type Pending = PendingSpeech<FileSpeechMarker>;
type Recorder = TranscriptRecorder<
    CloudFirstTranscriber<ReqwestSender>,
    Box<dyn SpeakerIdentification>,
    SystemTiming,
    OnDemandArchive,
>;
type Daemon = DaemonRequest<ProductionKit, Pending, StandardErrorNotes>;

fn transcriber_of(
    configuration: &ListenerConfiguration,
    runtime: &Handle,
    avatar: &Configuration,
) -> io::Result<CloudFirstTranscriber<ReqwestSender>> {
    CloudFirstTranscriber::from_environment(runtime.clone(), avatar, configuration.local_only)
}

fn recorder_of(
    directory: &Path,
    configuration: &ListenerConfiguration,
    marks_strangers: Arc<AtomicBool>,
    runtime: &Handle,
    avatar: &Configuration,
) -> io::Result<Recorder> {
    let identifies = configuration.identify_speakers || configuration.hears_a_room_conversation();
    Ok(TranscriptRecorder::new(RecorderParts {
        transcript_path: directory.join(TRANSCRIPT_FILE),
        embeddings_path: directory.join(EMBEDDINGS_FILE),
        language: configuration.language.clone(),
        marks_strangers,
        transcriber: transcriber_of(configuration, runtime, avatar)?,
        identifier: identifier_for(identifies, &avatar.asset_locations()),
        timing: SystemTiming,
        archive: OnDemandArchive::at_default_path(),
    }))
}

fn daemon_of(
    directory: &Path,
    configuration: ListenerConfiguration,
    kit: ProductionKit,
) -> io::Result<Daemon> {
    let stopping = StopFlag::new();
    stop_on_sigterm(stopping.clone())?;
    let marker = FileSpeechMarker::new(directory.join(SPEECH_IN_PROGRESS_MARKER));
    Ok(DaemonRequest {
        kit,
        pending: Arc::new(PendingSpeech::new(marker)?),
        stopping,
        notes: StandardErrorNotes,
        configuration,
    })
}

fn unreadable(failure: &io::Error) -> io::Error {
    io::Error::other(format!("{CONFIGURATION_FILE}: {failure}"))
}

fn is_anyone_enrolled() -> bool {
    voice_profiles()
        .names()
        .is_ok_and(|names| !names.is_empty())
}

fn ears_for(
    configuration: &ListenerConfiguration,
    avatar: &Configuration,
    directory: &Path,
) -> Option<RoomEars> {
    if !configuration.hears_a_room_conversation() {
        return None;
    }
    if !is_anyone_enrolled() {
        note_unmet_choice(avatar, directory);
        return None;
    }
    room_ears(avatar, directory)
}

pub(crate) fn run(avatar: &Configuration) -> io::Result<()> {
    let directory = session_directory();
    let configuration = read_configuration(&directory).map_err(|failure| unreadable(&failure))?;
    let runtime = Builder::new_multi_thread().enable_all().build()?;
    let handle = runtime.handle();
    let (voices, kit) = thread::scope(|scope| {
        let voices = scope.spawn(|| ears_for(&configuration, avatar, &directory));
        let kit = ProductionKit::load(&configuration, handle, avatar);
        (voices.join(), kit)
    });
    let voices = voices.map_err(|_| io::Error::other("loading the enrolled voices panicked"))?;
    let marks_strangers = voices
        .as_ref()
        .map_or_else(Arc::default, |ears| ears.marks_strangers.clone());
    let mut recorder = recorder_of(&directory, &configuration, marks_strangers, handle, avatar)?;
    let mut daemon = daemon_of(&directory, configuration, kit?.hearing_through(voices))?;
    run_daemon(&mut daemon, &mut recorder);
    Ok(())
}
