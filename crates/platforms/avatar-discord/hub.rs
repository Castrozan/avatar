use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use super::configuration::BridgeConfiguration;
use super::slot::Slot;
use crate::presence::Snowflake;

pub(super) struct Hub {
    pub(super) listener: Snowflake,
    pub(super) default_bot: String,
    pub(super) sounding: Arc<AtomicUsize>,
    slots: Vec<Arc<Slot>>,
}

impl Hub {
    pub(super) fn new(configuration: &BridgeConfiguration) -> Self {
        let slot = |bot: &super::configuration::BotConfiguration| {
            Arc::new(Slot::new(bot.name.clone(), bot.token_file.clone()))
        };
        Self {
            listener: configuration.listener,
            default_bot: configuration.default_bot.clone(),
            sounding: Arc::default(),
            slots: configuration.bots.iter().map(slot).collect(),
        }
    }

    pub(super) fn slots(&self) -> &[Arc<Slot>] {
        &self.slots
    }

    pub(super) fn slot(&self, name: Option<&str>) -> Option<&Arc<Slot>> {
        let name = name.unwrap_or(&self.default_bot);
        self.slots.iter().find(|slot| slot.name == name)
    }

    pub(super) fn vacant(&self) -> bool {
        let empty = |slot: &Arc<Slot>| slot.bridge.try_lock().is_ok_and(|held| held.is_none());
        self.slots.iter().all(empty)
    }
}
