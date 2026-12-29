use std::sync::Arc;

use songbird::CoreEvent;

use super::audio::CallAudio;
use super::room::Bridge;
use crate::control::{Outcome, Refusal};
use crate::presence::{Snowflake, Stay, VoiceChannel};

const HEARD_EVENTS: [CoreEvent; 3] = [
    CoreEvent::SpeakingStateUpdate,
    CoreEvent::ClientDisconnect,
    CoreEvent::VoiceTick,
];

pub(super) async fn join(bridge: &Arc<Bridge>, channel: Option<Snowflake>) -> Outcome {
    match channel {
        Some(channel) => join_channel(bridge, channel).await,
        None => join_the_listener(bridge).await,
    }
}

async fn join_the_listener(bridge: &Arc<Bridge>) -> Outcome {
    match bridge.listener_place() {
        Some(place) => join_at(bridge, place, Stay::WithListener).await,
        None => Outcome::refused(Refusal::ListenerNotInAVoiceChannel),
    }
}

async fn join_channel(bridge: &Arc<Bridge>, channel: Snowflake) -> Outcome {
    match bridge.place_of(channel) {
        Some(place) => join_at(bridge, place, Stay::WithAnyone).await,
        None => Outcome::refused(Refusal::UnknownChannel),
    }
}

async fn join_at(bridge: &Arc<Bridge>, place: VoiceChannel, stay: Stay) -> Outcome {
    if bridge.is_in(place) {
        bridge.enter(place, stay);
        return Outcome::DONE;
    }
    disconnect(bridge).await;
    connect(bridge, place, stay).await
}

async fn connect(bridge: &Arc<Bridge>, place: VoiceChannel, stay: Stay) -> Outcome {
    hear(bridge, place).await;
    let joining = bridge.songbird.join(place.guild, place.channel);
    if joining.await.is_err() {
        drop(bridge.songbird.remove(place.guild).await);
        return Outcome::refused(Refusal::VoiceConnectionFailed);
    }
    bridge.enter(place, stay);
    Outcome::DONE
}

async fn hear(bridge: &Arc<Bridge>, place: VoiceChannel) {
    let call = bridge.songbird.get_or_insert(place.guild);
    let mut call = call.lock().await;
    for event in HEARD_EVENTS {
        let bridge = Arc::clone(bridge);
        call.add_global_event(event.into(), CallAudio { bridge });
    }
}

pub(super) async fn disconnect(bridge: &Bridge) {
    let left = bridge.forget_the_call();
    if let Some(place) = left {
        drop(bridge.songbird.remove(place.guild).await);
    }
}
