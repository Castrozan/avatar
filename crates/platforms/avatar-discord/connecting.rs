use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use songbird::driver::{Channels, DecodeConfig, DecodeMode, SampleRate};
use songbird::shards::TwilightMap;
use songbird::{Config, Songbird};
use twilight_gateway::Shard;

use super::hub::Hub;
use super::room::Bridge;
use super::slot::Slot;
use super::{gateway, keeping};
use crate::control::Refusal;
use crate::presence::Snowflake;

const IDENTIFY_LIMIT: Duration = Duration::from_secs(20);

fn token_of(slot: &Slot) -> Result<String, Refusal> {
    let text = std::fs::read_to_string(&slot.token_file).map_err(|_| {
        eprintln!("discord bot {}: its token file cannot be read", slot.name);
        Refusal::GatewayRefused
    })?;
    Ok(text.trim().to_owned())
}

async fn identity_of(shard: &mut Shard) -> Result<Snowflake, Refusal> {
    let identified = tokio::time::timeout(IDENTIFY_LIMIT, gateway::identified(shard)).await;
    let identity = identified.ok().flatten().ok_or(Refusal::GatewayRefused)?;
    Ok(identity.user.id.into_nonzero())
}

fn songbird_of(shard: &Shard, bot: Snowflake) -> Songbird {
    let senders = HashMap::from([(shard.id().number(), shard.sender())]);
    let decoding = DecodeConfig::new(Channels::Mono, SampleRate::Hz16000);
    let config = Config::default().decode_mode(DecodeMode::Decode(decoding));
    Songbird::twilight_from_config(Arc::new(TwilightMap::new(senders)), bot, config)
}

pub(super) async fn connect(hub: &Hub, slot: &Arc<Slot>) -> Result<Arc<Bridge>, Refusal> {
    let mut shard = gateway::open(token_of(slot)?);
    let bot = identity_of(&mut shard).await?;
    let songbird = songbird_of(&shard, bot);
    let bridge = Arc::new(Bridge::new(
        songbird,
        bot,
        hub.listener,
        Arc::clone(&hub.sounding),
    ));
    gateway::learn_guilds(&mut shard, &bridge).await;
    tokio::spawn(keeping::keep(shard, Arc::clone(&bridge), Arc::clone(slot)));
    Ok(bridge)
}
