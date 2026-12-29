use serde::{Deserialize, Serialize};

use super::{Snowflake, VoiceChannel, VoicePresence};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Stay {
    #[default]
    WithListener,
    WithAnyone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occupant {
    pub id: String,
    pub name: String,
    pub bot: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallStatus {
    pub joined: bool,
    pub listener_present: bool,
    pub channel: Option<String>,
    pub present: Vec<Occupant>,
}

#[must_use]
pub fn call_status(
    presence: &VoicePresence,
    call: Option<VoiceChannel>,
    bot: Snowflake,
    listener: Snowflake,
) -> CallStatus {
    let joined = call.is_some_and(|place| presence.occupies(bot, place));
    let place = call.filter(|_| joined);
    CallStatus {
        joined,
        listener_present: place.is_some_and(|place| presence.occupies(listener, place)),
        channel: place.map(|place| place.channel.to_string()),
        present: place.map_or_else(Vec::new, |place| occupants(presence, place, bot)),
    }
}

fn occupants(presence: &VoicePresence, place: VoiceChannel, bot: Snowflake) -> Vec<Occupant> {
    let others = presence.occupants(place).into_iter();
    others
        .filter(|user| *user != bot)
        .map(|user| Occupant {
            id: user.to_string(),
            name: presence.name_of(user),
            bot: presence.is_bot(user),
        })
        .collect()
}

#[must_use]
pub fn staying(
    presence: &VoicePresence,
    call: Option<VoiceChannel>,
    bot: Snowflake,
    listener: Snowflake,
    stay: Stay,
) -> bool {
    let Some(place) = call.filter(|place| presence.occupies(bot, *place)) else {
        return false;
    };
    match stay {
        Stay::WithListener => presence.occupies(listener, place),
        Stay::WithAnyone => presence.people_in(place) > 0,
    }
}
