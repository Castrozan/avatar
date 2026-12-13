use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use songbird::driver::{Channels, DecodeConfig, DecodeMode, SampleRate};
use songbird::shards::TwilightMap;
use songbird::{Config, Songbird};
use tokio::net::UnixListener;
use twilight_gateway::Shard;

use super::configuration::BridgeConfiguration;
use super::room::Bridge;
use super::{calls, gateway, lifetime, server};
use crate::presence::Snowflake;

pub async fn serve(configuration: BridgeConfiguration) -> io::Result<()> {
    let _instance = server::only_instance(&configuration.socket)?;
    let mut shard = gateway::open(configuration.token);
    let bridge = connected(&mut shard, configuration.listener).await?;
    let listener = server::bind(&configuration.socket)?;
    until_finished(&mut shard, listener, &bridge).await;
    drop(std::fs::remove_file(&configuration.socket));
    wound_down(&mut shard, &bridge).await;
    Ok(())
}

async fn wound_down(shard: &mut Shard, bridge: &Bridge) {
    left_the_call(shard, bridge).await;
    gateway::close(shard, bridge).await;
}

async fn left_the_call(shard: &mut Shard, bridge: &Bridge) {
    tokio::select! {
        () = gateway::follow(shard, bridge) => {}
        () = calls::hang_up(bridge) => {}
    }
}

async fn connected(shard: &mut Shard, listener: Snowflake) -> io::Result<Arc<Bridge>> {
    let refused = || io::Error::other("the Discord gateway refused the session");
    let identity = gateway::identified(shard).await.ok_or_else(refused)?;
    let bridge = Arc::new(bridge(shard, identity.user.id.into_nonzero(), listener));
    gateway::learn_guilds(shard, &bridge, identity.guilds.len()).await;
    Ok(bridge)
}

fn bridge(shard: &Shard, bot: Snowflake, listener: Snowflake) -> Bridge {
    let senders = HashMap::from([(shard.id().number(), shard.sender())]);
    let decoding = DecodeConfig::new(Channels::Mono, SampleRate::Hz16000);
    let config = Config::default().decode_mode(DecodeMode::Decode(decoding));
    let senders = Arc::new(TwilightMap::new(senders));
    Bridge::new(
        Songbird::twilight_from_config(senders, bot, config),
        bot,
        listener,
    )
}

async fn until_finished(shard: &mut Shard, listener: UnixListener, bridge: &Arc<Bridge>) {
    tokio::select! {
        () = connection_lost(shard, listener, bridge) => {}
        () = lifetime::ended(bridge) => {}
    }
}

async fn connection_lost(shard: &mut Shard, listener: UnixListener, bridge: &Arc<Bridge>) {
    tokio::select! {
        () = gateway::follow(shard, bridge) => {}
        () = server::serve(listener, Arc::clone(bridge)) => {}
    }
}
