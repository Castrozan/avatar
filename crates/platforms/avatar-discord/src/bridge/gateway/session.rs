use std::time::Duration;

use futures_util::StreamExt as _;
use twilight_gateway::{
    CloseFrame, Event, EventTypeFlags, Intents, Message, Shard, ShardId, StreamExt as _,
};
use twilight_model::gateway::payload::incoming::Ready;

use super::observing::note;
use crate::bridge::room::Bridge;

const WATCHED: EventTypeFlags = EventTypeFlags::READY
    .union(EventTypeFlags::GUILD_CREATE)
    .union(EventTypeFlags::VOICE_STATE_UPDATE)
    .union(EventTypeFlags::VOICE_SERVER_UPDATE);
const GUILDS_LIMIT: Duration = Duration::from_secs(5);
const FLUSH_LIMIT: Duration = Duration::from_millis(300);
const CLOSE_LIMIT: Duration = Duration::from_secs(5);

pub(in crate::bridge) fn open(token: String) -> Shard {
    let intents = Intents::GUILDS | Intents::GUILD_VOICE_STATES;
    Shard::new(ShardId::ONE, token, intents)
}

async fn next_event(shard: &mut Shard) -> Option<Event> {
    let mut received = shard.next_event(WATCHED).await?;
    while received.is_err() {
        received = shard.next_event(WATCHED).await?;
    }
    received.ok()
}

fn ready(event: Event) -> Option<Ready> {
    match event {
        Event::Ready(ready) => Some(ready),
        _ => None,
    }
}

pub(in crate::bridge) async fn identified(shard: &mut Shard) -> Option<Ready> {
    let mut identity = None;
    while identity.is_none() {
        identity = ready(next_event(shard).await?);
    }
    identity
}

async fn every_guild(shard: &mut Shard, bridge: &Bridge, guilds: usize) -> Option<()> {
    let mut unknown = guilds;
    while unknown > 0 {
        unknown -= guilds_absorbed(shard, bridge).await?;
    }
    Some(())
}

async fn guilds_absorbed(shard: &mut Shard, bridge: &Bridge) -> Option<usize> {
    let event = next_event(shard).await?;
    absorb(bridge, &event).await;
    Some(usize::from(matches!(event, Event::GuildCreate(_))))
}

pub(in crate::bridge) async fn learn_guilds(shard: &mut Shard, bridge: &Bridge, guilds: usize) {
    let learning = every_guild(shard, bridge, guilds);
    drop(tokio::time::timeout(GUILDS_LIMIT, learning).await);
}

pub(in crate::bridge) async fn follow(shard: &mut Shard, bridge: &Bridge) {
    while let Some(event) = next_event(shard).await {
        absorb(bridge, &event).await;
    }
}

pub(in crate::bridge) async fn close(shard: &mut Shard, bridge: &Bridge) {
    drop(tokio::time::timeout(FLUSH_LIMIT, follow(shard, bridge)).await);
    shard.close(CloseFrame::NORMAL);
    drop(tokio::time::timeout(CLOSE_LIMIT, acknowledged(shard)).await);
}

async fn acknowledged(shard: &mut Shard) {
    while let Some(Ok(Message::Text(_))) = shard.next().await {}
}

async fn absorb(bridge: &Bridge, event: &Event) {
    note(bridge, event);
    bridge.songbird.process(event).await;
}
