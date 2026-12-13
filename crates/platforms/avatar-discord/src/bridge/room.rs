use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use songbird::{Call, Songbird};
use tokio::sync::{Mutex as TurnMutex, Notify, broadcast, watch};

use crate::mixing::{Audience, Speaker, speaker};
use crate::presence::{CallStatus, Snowflake, VoiceChannel, VoicePresence, call_status};

const BUFFERED_FRAMES: usize = 256;

#[derive(Default)]
pub(super) struct Room {
    pub(super) presence: VoicePresence,
    pub(super) call: Option<VoiceChannel>,
    pub(super) sources: HashMap<u32, Snowflake>,
    joined: watch::Sender<bool>,
}

pub(super) struct Bridge {
    pub(super) songbird: Songbird,
    pub(super) bot: Snowflake,
    pub(super) listener: Snowflake,
    pub(super) frames: broadcast::Sender<Arc<[u8]>>,
    pub(super) hung_up: Notify,
    pub(super) connecting: TurnMutex<()>,
    pub(super) clips_playing: AtomicUsize,
    room: Mutex<Room>,
}

impl Bridge {
    pub(super) fn new(songbird: Songbird, bot: Snowflake, listener: Snowflake) -> Self {
        Self {
            songbird,
            bot,
            listener,
            frames: broadcast::channel(BUFFERED_FRAMES).0,
            hung_up: Notify::new(),
            connecting: TurnMutex::default(),
            clips_playing: AtomicUsize::default(),
            room: Mutex::default(),
        }
    }

    pub(super) fn room(&self) -> MutexGuard<'_, Room> {
        self.room.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn status(&self) -> CallStatus {
        self.status_in(&self.room())
    }

    fn status_in(&self, room: &Room) -> CallStatus {
        call_status(&room.presence, room.call, self.bot, self.listener)
    }

    fn announce(&self, room: &Room) {
        let joined = self.status_in(room).joined;
        room.joined
            .send_if_modified(|known| std::mem::replace(known, joined) != joined);
    }

    pub(super) fn enter(&self, place: VoiceChannel) {
        let mut room = self.room();
        room.call = Some(place);
        self.announce(&room);
    }

    pub(super) fn forget_the_call(&self) -> Option<VoiceChannel> {
        let mut room = self.room();
        room.sources.clear();
        let left = room.call.take();
        self.announce(&room);
        left
    }

    pub(super) fn refresh(&self) {
        self.announce(&self.room());
    }

    pub(super) async fn left(&self) {
        let mut joined = self.room().joined.subscribe();
        drop(joined.wait_for(|joined| !joined).await);
    }

    pub(super) fn listener_place(&self) -> Option<VoiceChannel> {
        self.room().presence.channel_of(self.listener)
    }

    pub(super) fn call(&self) -> Option<Arc<TurnMutex<Call>>> {
        let place = self.room().call?;
        self.songbird.get(place.guild)
    }

    pub(super) fn audience(&self) -> Audience {
        match self.clips_playing.load(Ordering::Relaxed) {
            0 => Audience::Everyone,
            _ => Audience::ListenerOnly,
        }
    }

    pub(super) fn speaker(&self, room: &Room, source: u32) -> Speaker {
        let user = room.sources.get(&source).copied();
        speaker(user, self.listener, |user| room.presence.is_bot(user))
    }
}
