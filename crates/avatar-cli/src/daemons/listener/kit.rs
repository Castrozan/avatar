use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use avatar_listening::barge_in::decision::BargeIn;
use avatar_listening::barge_in::reply_link::control_socket::ReplyLink;
use avatar_listening::listener::capture::{Attention, NoBargeIn, ProcessCapture, SavingCapture};
use avatar_listening::listener::daemon::{ListenerConfiguration, ListenerKit};
use avatar_listening::listener::onnx::SileroVoiceActivity;
use tokio::runtime::Handle;
use tokio::sync::watch;

use super::attention::{RoomEars, attention_to};
use super::hearing::{Hearing, ReplyHandle};
use super::meeting_audio::MeetingAudio;
use super::models::{TurnJudge, load_turn_judge, load_voice_activity, voice_activity_path};
use crate::support::configuration::Configuration;
use crate::support::mac_capture::capture_words;

type CaptureWords = fn(&str) -> Vec<String>;

struct BargeInSetup {
    link: Arc<ReplyLink>,
    voice_activity: PathBuf,
    runtime: Handle,
    _stop: watch::Sender<bool>,
}

async fn follow(link: Arc<ReplyLink>) {
    link.follow().await;
}

fn start_link(runtime: &Handle, url: String) -> (Arc<ReplyLink>, watch::Sender<bool>) {
    let (stop, stopping) = watch::channel(false);
    let link = ReplyLink::new(url, stopping);
    runtime.spawn(follow(Arc::clone(&link)));
    (link, stop)
}

impl BargeInSetup {
    fn open(runtime: &Handle, configuration: &Configuration) -> io::Result<Self> {
        let voice_activity = voice_activity_path(&configuration.asset_locations())?;
        load_voice_activity(&voice_activity)?;
        let (link, stop) = start_link(runtime, configuration.websocket_url());
        Ok(Self {
            link,
            voice_activity,
            runtime: runtime.clone(),
            _stop: stop,
        })
    }

    fn hearing(&self) -> Option<BargeIn<ReplyHandle, SileroVoiceActivity>> {
        let activity = load_voice_activity(&self.voice_activity).ok()?;
        let reply = ReplyHandle::new(Arc::clone(&self.link), self.runtime.clone());
        Some(BargeIn::new(reply, activity))
    }
}

pub(super) struct ProductionKit {
    judge: TurnJudge,
    barge_in: Option<BargeInSetup>,
    meeting_audio: Option<MeetingAudio>,
    voices: Option<RoomEars>,
}

impl ProductionKit {
    pub(super) fn load(
        configuration: &ListenerConfiguration,
        runtime: &Handle,
        avatar: &Configuration,
    ) -> io::Result<Self> {
        let judge = load_turn_judge(avatar)?;
        let barge_in = configuration
            .barge_in
            .then(|| BargeInSetup::open(runtime, avatar));
        Ok(Self {
            judge,
            barge_in: barge_in.transpose()?,
            meeting_audio: MeetingAudio::of(configuration),
            voices: None,
        })
    }

    pub(super) fn hearing_through(self, voices: Option<RoomEars>) -> Self {
        Self { voices, ..self }
    }
}

impl ListenerKit for ProductionKit {
    type Launcher = SavingCapture<ProcessCapture<CaptureWords>, MeetingAudio>;
    type Judge = TurnJudge;
    type Hearing = Hearing;
    type Listening = Box<dyn Attention>;

    fn launcher(&self) -> Self::Launcher {
        let capture = ProcessCapture::new(capture_words as CaptureWords);
        SavingCapture::new(capture, self.meeting_audio.clone())
    }

    fn attention(&self) -> Box<dyn Attention> {
        attention_to(self.voices.as_ref())
    }

    fn judge(&self) -> TurnJudge {
        self.judge.clone()
    }

    fn hearing(&self) -> Hearing {
        let barging = self.barge_in.as_ref().and_then(BargeInSetup::hearing);
        barging.map_or(Hearing::Silent(NoBargeIn), boxed)
    }
}

fn boxed(hearing: BargeIn<ReplyHandle, SileroVoiceActivity>) -> Hearing {
    Hearing::Barging(Box::new(hearing))
}
