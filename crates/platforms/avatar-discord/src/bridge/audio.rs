use std::sync::Arc;

use async_trait::async_trait;
use songbird::events::context_data::VoiceTick;
use songbird::model::payload::{ClientDisconnect, Speaking};
use songbird::{Event, EventContext, EventHandler};
use tokio::io::AsyncWriteExt;
use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

use super::room::{Bridge, Room};
use crate::mixing::{Audience, frame_bytes, heard, mix};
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
        let audience = self.bridge.audience();
        let frame = mix(self.heard_voices(&self.bridge.room(), tick, audience));
        drop(self.bridge.frames.send(frame_bytes(&frame).into()));
    }

    fn heard_voices<'tick>(
        &self,
        room: &Room,
        tick: &'tick VoiceTick,
        audience: Audience,
    ) -> Vec<&'tick [i16]> {
        let voices = tick.speaking.iter();
        voices
            .filter(|(source, _)| heard(self.bridge.speaker(room, **source), audience))
            .filter_map(|(_, voice)| voice.decoded_voice.as_deref())
            .collect()
    }
}

async fn next_frame(frames: &mut Receiver<Arc<[u8]>>) -> Option<Arc<[u8]>> {
    let mut received = frames.recv().await;
    while matches!(received, Err(RecvError::Lagged(_))) {
        received = frames.recv().await;
    }
    received.ok()
}

async fn relayed(frames: &mut Receiver<Arc<[u8]>>, output: &mut OwnedWriteHalf) -> Option<()> {
    let frame = next_frame(frames).await?;
    output.write_all(&frame).await.ok()
}

pub(super) async fn relay(bridge: &Bridge, mut output: OwnedWriteHalf) {
    let mut frames = bridge.frames.subscribe();
    while relayed(&mut frames, &mut output).await.is_some() {}
}
