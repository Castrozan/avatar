use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use songbird::{Call, Songbird};
use tokio::sync::{Mutex as TurnMutex, Notify, broadcast, watch};

use crate::mixing::{Audience, Speaker, Tick, speaker};
use crate::presence::{
    CallStatus, Occupant, Snowflake, Stay, VoiceChannel, VoicePresence, call_status, staying,
};

const BUFFERED_TICKS: usize = 256;

#[derive(Default)]
pub(super) struct Room {
    pub(super) presence: VoicePresence,
    pub(super) call: Option<VoiceChannel>,
    pub(super) sources: HashMap<u32, Snowflake>,
    stay: Stay,
    joined: watch::Sender<bool>,
    crowd: watch::Sender<Vec<Occupant>>,
}

pub(super) struct Bridge {
    pub(super) songbird: Songbird,
    pub(super) bot: Snowflake,
    pub(super) listener: Snowflake,
    pub(super) ticks: broadcast::Sender<Arc<Tick>>,
    pub(super) hung_up: Notify,
    pub(super) closed: watch::Sender<bool>,
    pub(super) sounding: Arc<AtomicUsize>,
    room: Mutex<Room>,
}

impl Bridge {
    pub(super) fn new(
        songbird: Songbird,
        bot: Snowflake,
        listener: Snowflake,
        sounding: Arc<AtomicUsize>,
    ) -> Self {
        Self {
            songbird,
            bot,
            listener,
            ticks: broadcast::channel(BUFFERED_TICKS).0,
            hung_up: Notify::new(),
            closed: watch::channel(false).0,
            sounding,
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

    pub(super) fn staying(&self) -> bool {
        let room = self.room();
        let (call, stay) = (room.call, room.stay);
        staying(&room.presence, call, self.bot, self.listener, stay)
    }

    fn announce(&self, room: &Room) {
        let status = self.status_in(room);
        let joined = status.joined;
        room.joined
            .send_if_modified(|known| std::mem::replace(known, joined) != joined);
        room.crowd
            .send_if_modified(|known| std::mem::replace(known, status.present.clone()) != status.present);
    }

    pub(super) fn enter(&self, place: VoiceChannel, stay: Stay) {
        let mut room = self.room();
        room.call = Some(place);
        room.stay = stay;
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

    pub(super) fn crowd(&self) -> watch::Receiver<Vec<Occupant>> {
        self.room().crowd.subscribe()
    }

    pub(super) fn listener_place(&self) -> Option<VoiceChannel> {
        self.room().presence.channel_of(self.listener)
    }

    pub(super) fn is_in(&self, place: VoiceChannel) -> bool {
        let room = self.room();
        room.call == Some(place) && self.status_in(&room).joined
    }

    pub(super) fn place_of(&self, channel: Snowflake) -> Option<VoiceChannel> {
        self.room().presence.voice_channel(channel)
    }

    pub(super) fn call(&self) -> Option<Arc<TurnMutex<Call>>> {
        let place = self.room().call?;
        self.songbird.get(place.guild)
    }

    pub(super) fn audience(&self) -> Audience {
        match self.sounding.load(Ordering::Relaxed) {
            0 => Audience::Everyone,
            _ => Audience::ListenerOnly,
        }
    }

    pub(super) fn speaker(&self, room: &Room, source: u32) -> Speaker {
        let user = room.sources.get(&source).copied();
        speaker(user, self.listener, |user| room.presence.is_bot(user))
    }
}
