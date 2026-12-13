use std::sync::Arc;

use songbird::CoreEvent;

use super::audio::CallAudio;
use super::room::Bridge;
use crate::control::{Outcome, Refusal};
use crate::presence::VoiceChannel;

const HEARD_EVENTS: [CoreEvent; 3] = [
    CoreEvent::SpeakingStateUpdate,
    CoreEvent::ClientDisconnect,
    CoreEvent::VoiceTick,
];

pub(super) async fn join(bridge: &Arc<Bridge>) -> Outcome {
    let _turn = bridge.connecting.lock().await;
    if bridge.status().listener_present {
        return Outcome::DONE;
    }
    disconnect(bridge).await;
    join_the_listener(bridge).await
}

async fn join_the_listener(bridge: &Arc<Bridge>) -> Outcome {
    match bridge.listener_place() {
        Some(place) => connect(bridge, place).await,
        None => Outcome::refused(Refusal::ListenerNotInAVoiceChannel),
    }
}

async fn connect(bridge: &Arc<Bridge>, place: VoiceChannel) -> Outcome {
    hear(bridge, place).await;
    let joining = bridge.songbird.join(place.guild, place.channel);
    if joining.await.is_err() {
        drop(bridge.songbird.remove(place.guild).await);
        return Outcome::refused(Refusal::VoiceConnectionFailed);
    }
    bridge.enter(place);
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

pub(super) async fn hang_up(bridge: &Bridge) {
    let _turn = bridge.connecting.lock().await;
    disconnect(bridge).await;
}

async fn disconnect(bridge: &Bridge) {
    let left = bridge.forget_the_call();
    if let Some(place) = left {
        drop(bridge.songbird.remove(place.guild).await);
    }
}
