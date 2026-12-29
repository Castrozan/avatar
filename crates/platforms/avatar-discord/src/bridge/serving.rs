use std::io;
use std::sync::Arc;

use super::configuration::BridgeConfiguration;
use super::hub::Hub;
use super::{keeping, lifetime, server};

pub async fn serve(configuration: BridgeConfiguration) -> io::Result<()> {
    let _instance = server::only_instance(&configuration.socket)?;
    let hub = Arc::new(Hub::new(&configuration));
    let listener = server::bind(&configuration.socket)?;
    tokio::select! {
        () = server::serve(listener, Arc::clone(&hub)) => {}
        () = lifetime::ended(&hub) => {}
    }
    drop(std::fs::remove_file(&configuration.socket));
    wound_down(&hub).await;
    Ok(())
}

async fn wound_down(hub: &Hub) {
    for slot in hub.slots() {
        if let Some(bridge) = slot.bridge.lock().await.take() {
            keeping::close(&bridge).await;
        }
    }
}
