use std::sync::Arc;

use async_trait::async_trait;
use songbird::events::context_data::VoiceTick;
use songbird::model::payload::{ClientDisconnect, Speaking};
use songbird::{Event, EventContext, EventHandler};

use super::room::Bridge;
use crate::mixing::{HeardVoice, Tick};
use crate::presence::Snowflake;

pub(super) struct CallAudio {
    pub(super) bridge: Arc<Bridge>,
}

#[async_trait]
impl EventHandler for CallAudio {
    async fn act(&self, context: &EventContext<'_>) -> Option<Event> {
        match context {
            EventContext::SpeakingStateUpdate(speaking) => self.remember(speaking),
            EventContext::ClientDisconnect(gone) => self.forget(*gone),
            EventContext::VoiceTick(tick) => self.broadcast(tick),
            _ => {}
        }
        None
    }
}

impl CallAudio {
    fn remember(&self, speaking: &Speaking) {
        let user = speaking.user_id.and_then(|user| Snowflake::new(user.0));
        user.map(|user| self.bridge.room().sources.insert(speaking.ssrc, user));
    }

    fn forget(&self, gone: ClientDisconnect) {
        let user = Snowflake::new(gone.user_id.0);
        let mut room = self.bridge.room();
        room.sources.retain(|_, known| Some(*known) != user);
    }

    fn broadcast(&self, tick: &VoiceTick) {
        let voices = self.heard_voices(tick);
        drop(self.bridge.ticks.send(Arc::new(Tick { voices })));
    }

    fn heard_voices(&self, tick: &VoiceTick) -> Vec<HeardVoice> {
        let room = self.bridge.room();
        tick.speaking
            .iter()
            .filter_map(|(source, voice)| {
                let pcm = voice.decoded_voice.as_deref()?;
                Some(HeardVoice {
                    user: room.sources.get(source).copied(),
                    speaker: self.bridge.speaker(&room, *source),
                    pcm: pcm.to_vec(),
                })
            })
            .collect()
    }
}
