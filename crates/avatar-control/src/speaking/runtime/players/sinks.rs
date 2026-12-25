use std::path::Path;
use std::sync::Arc;

use super::seat_failure::seat_failure;
use super::{PlaybackFailure, PlaybackTarget, Players, RunningPlayback};
use crate::playback::{AudioPlayer, Playback, PlaybackReport, ProgramAudioPlayer, PulseSinkPlayer};

const LIP_SYNC_SINK: &str = "AvatarLipSync";
const MIC_SINK: &str = "AvatarMic";
const SPEAKER_SINK: &str = "default";
const DISCORD_PLAY: [&str; 2] = ["discord-voice", "play"];
const SEAT_PLAY: [&str; 2] = ["mac", "play"];

#[derive(Debug, Clone)]
pub struct PlayerPrograms {
    pub paplay: String,
    pub avatar: String,
}

impl Default for PlayerPrograms {
    fn default() -> Self {
        Self {
            paplay: "paplay".to_owned(),
            avatar: "avatar".to_owned(),
        }
    }
}

pub struct SinkPlayers {
    lip_sync: PulseSinkPlayer,
    mic: PulseSinkPlayer,
    speakers: PulseSinkPlayer,
    discord: ProgramAudioPlayer,
    seat: ProgramAudioPlayer,
}

impl SinkPlayers {
    #[must_use]
    pub fn new(programs: &PlayerPrograms, runtime_directory: &str) -> Self {
        let paplay = programs.paplay.as_str();
        Self {
            lip_sync: PulseSinkPlayer::only_sink(paplay, LIP_SYNC_SINK, runtime_directory),
            mic: PulseSinkPlayer::only_sink(paplay, MIC_SINK, runtime_directory),
            speakers: PulseSinkPlayer::new(paplay, SPEAKER_SINK, runtime_directory),
            discord: ProgramAudioPlayer::new(&programs.avatar, words(DISCORD_PLAY)),
            seat: ProgramAudioPlayer::new(&programs.avatar, words(SEAT_PLAY)),
        }
    }

    fn player(&self, target: PlaybackTarget) -> &dyn AudioPlayer {
        match target {
            PlaybackTarget::LipSync => &self.lip_sync,
            PlaybackTarget::Mic => &self.mic,
            PlaybackTarget::Speakers => &self.speakers,
            PlaybackTarget::Discord => &self.discord,
            PlaybackTarget::Seat => &self.seat,
        }
    }
}

impl Players for SinkPlayers {
    fn start(&self, target: PlaybackTarget, audio_path: &Path) -> RunningPlayback {
        let failure_of = match target {
            PlaybackTarget::Seat => seat_failure,
            _ => |_: &PlaybackReport| None,
        };
        running(self.player(target).play(audio_path), failure_of)
    }
}

fn words(words: [&str; 2]) -> Vec<String> {
    words.map(str::to_owned).to_vec()
}

fn running(
    playback: Playback,
    failure_of: fn(&PlaybackReport) -> PlaybackFailure,
) -> RunningPlayback {
    let handle = playback.stop_handle();
    RunningPlayback {
        stop: Arc::new(move || handle.stop()),
        finished: Box::pin(async move { failure_of(&playback.finished().await) }),
    }
}
