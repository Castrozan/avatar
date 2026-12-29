use std::sync::Arc;
use std::time::Duration;

use twilight_gateway::Shard;

use super::room::Bridge;
use super::slot::Slot;
use super::{calls, gateway, lifetime};

const CLOSE_WAIT: Duration = Duration::from_secs(15);

pub(super) async fn keep(mut shard: Shard, bridge: Arc<Bridge>, slot: Arc<Slot>) {
    tokio::select! {
        () = gateway::follow(&mut shard, &bridge) => {}
        () = lifetime::stay_over(&bridge) => {}
        () = bridge.hung_up.notified() => {}
    }
    left_the_call(&mut shard, &bridge).await;
    gateway::close(&mut shard, &bridge).await;
    bridge.closed.send_replace(true);
    slot.release(&bridge).await;
}

async fn left_the_call(shard: &mut Shard, bridge: &Bridge) {
    tokio::select! {
        () = gateway::follow(shard, bridge) => {}
        () = calls::disconnect(bridge) => {}
    }
}

pub(super) async fn close(bridge: &Bridge) {
    bridge.hung_up.notify_one();
    let mut closed = bridge.closed.subscribe();
    drop(tokio::time::timeout(CLOSE_WAIT, closed.wait_for(|closed| *closed)).await);
}
