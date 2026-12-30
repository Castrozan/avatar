use std::io;
use std::sync::Arc;

use avatar_listening::barge_in::decision::BargeIn;
use avatar_listening::barge_in::reply_link::control_socket::ReplyLink;
use avatar_listening::listener::capture::{Attention, NoBargeIn, ProcessCapture, SavingCapture, is_discord_device};
use avatar_listening::listener::daemon::{ListenerConfiguration, ListenerKit};
use tokio::runtime::Handle;
use tokio::sync::watch;

use super::attention::{RoomEars, attention_to};
use super::call::DiscordCall;
use super::hearing::{Hearing, ReplyHandle};
use super::meeting_audio::MeetingAudio;
use super::models::{TurnJudge, load_turn_judge, load_voice_activity};
use crate::support::configuration::{Configuration, ScoredVoice};
use crate::support::mac_capture::capture_words;

type CaptureWords = fn(&str) -> Vec<String>;

struct BargeInSetup {
    link: Arc<ReplyLink>,
    avatar: Configuration,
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
        load_voice_activity(configuration)?;
        let (link, stop) = start_link(runtime, configuration.websocket_url());
        Ok(Self {
            link,
            avatar: configuration.clone(),
            runtime: runtime.clone(),
            _stop: stop,
        })
    }

    fn hearing(&self) -> Option<BargeIn<ReplyHandle, ScoredVoice>> {
        let activity = load_voice_activity(&self.avatar).ok()?;
        let reply = ReplyHandle::new(Arc::clone(&self.link), self.runtime.clone());
        Some(BargeIn::new(reply, activity))
    }
}

pub(super) struct ProductionKit {
    judge: TurnJudge,
    barge_in: Option<BargeInSetup>,
    meeting_audio: Option<MeetingAudio>,
    voices: Option<RoomEars>,
    call_owner: Option<String>,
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
            call_owner: avatar.discord.as_ref().map(|discord| discord.listener_user_id.clone()),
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
    type Call = DiscordCall;

    fn launcher(&self) -> Self::Launcher {
        let capture = ProcessCapture::new(capture_words as CaptureWords);
        SavingCapture::new(capture, self.meeting_audio.clone())
    }

    fn attention(&self) -> Box<dyn Attention> {
        attention_to(self.voices.as_ref())
    }

    fn call(&self, device: &str) -> Option<io::Result<DiscordCall>> {
        let in_a_call = is_discord_device(device) && self.meeting_audio.is_none();
        in_a_call.then(|| DiscordCall::open(device))
    }

    fn hearing_of(&self, user: &str) -> Hearing {
        if self.call_owner.as_deref() == Some(user) {
            self.hearing()
        } else {
            Hearing::Silent(NoBargeIn)
        }
    }

    fn judge(&self) -> TurnJudge {
        self.judge.clone()
    }

    fn hearing(&self) -> Hearing {
        let barging = self.barge_in.as_ref().and_then(BargeInSetup::hearing);
        barging.map_or(Hearing::Silent(NoBargeIn), boxed)
    }
}

fn boxed(hearing: BargeIn<ReplyHandle, ScoredVoice>) -> Hearing {
    Hearing::Barging(Box::new(hearing))
}
