use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::Mutex as TurnMutex;

use super::room::Bridge;

pub(super) struct Slot {
    pub(super) name: String,
    pub(super) token_file: PathBuf,
    pub(super) bridge: TurnMutex<Option<Arc<Bridge>>>,
}

impl Slot {
    pub(super) fn new(name: String, token_file: PathBuf) -> Self {
        Self {
            name,
            token_file,
            bridge: TurnMutex::default(),
        }
    }

    pub(super) async fn connected(&self) -> Option<Arc<Bridge>> {
        self.bridge.lock().await.clone()
    }

    pub(super) async fn release(&self, bridge: &Arc<Bridge>) {
        let mut held = self.bridge.lock().await;
        if held.as_ref().is_some_and(|known| Arc::ptr_eq(known, bridge)) {
            held.take();
        }
    }
}
